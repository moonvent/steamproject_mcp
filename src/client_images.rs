use anyhow::{Context, Result, ensure};
use image::GenericImageView;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use thirtyfour::prelude::*;

fn recipe() -> Result<crate::templates::ClientImages> {
    crate::templates::load()?
        .client_images
        .context("No reviewed Client Images recipe")
}

pub async fn identity(driver: &WebDriver, app: u32) -> Result<()> {
    let p = recipe()?;
    let url = driver.current_url().await?;
    ensure!(
        url.origin().ascii_serialization() == "https://partner.steamgames.com"
            && url.path() == p.path.replace("{app}", &app.to_string())
            && url.query().is_none(),
        "Template mismatch: wrong Client Images page or AppID"
    );
    crate::templates::unique(driver, &p.root).await?;
    let name = crate::templates::unique(driver, &p.identity)
        .await?
        .text()
        .await?;
    ensure!(
        name.trim().ends_with(&format!("({app})")),
        "Client Images identity mismatch"
    );
    ensure!(
        crate::templates::unique(driver, &p.heading)
            .await?
            .text()
            .await?
            == p.heading_text,
        "Client Images heading changed"
    );
    ensure!(
        driver
            .find_all(By::Css("input[type='password']"))
            .await?
            .is_empty(),
        "Not an authenticated editor"
    );
    Ok(())
}

async fn page(driver: &WebDriver, app: u32) -> Result<()> {
    let p = recipe()?;
    driver
        .goto(format!(
            "https://partner.steamgames.com{}",
            p.path.replace("{app}", &app.to_string())
        ))
        .await?;
    for _ in 0..100 {
        if identity(driver, app).await.is_ok() {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    anyhow::bail!("Client Images did not load; sign in manually or review recipe")
}

async fn form(driver: &WebDriver, app: u32, slot: &str) -> Result<WebElement> {
    identity(driver, app).await?;
    checked_form(driver, app, slot).await
}

async fn checked_form(driver: &WebDriver, app: u32, slot: &str) -> Result<WebElement> {
    let p = recipe()?;
    let s = p.slots.get(slot).context("Use shortcut or app slot")?;
    let f = crate::templates::unique(driver, &s.form).await?;
    let valid = driver.execute(r#"
      const [f,app,kind,action,file,submit,accept,callback,limit]=arguments;
      const one=(n,v)=>{const a=f.querySelectorAll('input[name="'+n+'"]');return a.length===1&&a[0].type==='hidden'&&a[0].value===String(v)};
      const files=f.querySelectorAll(file),buttons=f.querySelectorAll(submit);
      return f.tagName==='FORM'&&f.method.toLowerCase()==='post'&&f.enctype==='multipart/form-data'
        &&f.action==='https://partner.steamgames.com'+action&&one('appID',app)&&one('requestType',kind)&&one('MAX_FILE_SIZE',limit)
        &&f.querySelectorAll('input[type=hidden][name=sessionid]').length===1
        &&files.length===1&&files[0].accept===accept&&buttons.length===1
        &&(f.getAttribute('onsubmit')||'').replace(/\s/g,'')===`returnAIM.submit(this,{'onComplete':${callback}});`
        &&typeof window[callback]==='function';
    "#,vec![f.to_json()?,json!(app),json!(s.request_type),json!(p.action),json!(p.file),json!(p.submit),json!(s.accept),json!(p.callback),json!(p.max_bytes)]).await?;
    ensure!(
        valid.json().as_bool() == Some(true),
        "Template mismatch: client image upload form changed"
    );
    if slot == "shortcut" {
        let c = f.find_all(By::Css(&p.convert)).await?;
        ensure!(
            c.len() == 1
                && c[0].attr("type").await?.as_deref() == Some("checkbox")
                && c[0].attr("name").await?.as_deref() == Some("addappicon")
                && c[0].value().await?.as_deref() == Some("1"),
            "Shortcut conversion control changed"
        );
    }
    Ok(f)
}

async fn snapshot(driver: &WebDriver, app: u32) -> Result<Value> {
    identity(driver, app).await?;
    for slot in ["shortcut", "app"] {
        form(driver, app, slot).await?;
    }
    let result=driver.execute(r#"
      const selectors=arguments[0],out={};
      for(const s of selectors){const es=document.querySelectorAll(s);if(es.length!==1||es[0].tagName!=='IMG')throw Error('Client image preview changed');out[s]=es[0].src;}
      return out;
    "#,vec![json!(recipe()?.previews)]).await?;
    for value in result
        .json()
        .as_object()
        .context("Invalid client images")?
        .values()
    {
        asset_url(app, value.as_str().context("Invalid client image URL")?)?;
    }
    Ok(result.json().clone())
}

pub async fn inspect(driver: &WebDriver, app: u32) -> Result<Value> {
    page(driver, app).await?;
    let images = snapshot(driver, app).await?;
    crate::recording::checkpoint(driver, app, "client-images-read").await?;
    Ok(
        json!({"app_id":app,"images":images,"localized":false,"slots":["shortcut","app"],"max_bytes":recipe()?.max_bytes}),
    )
}

fn validate(file: &Path, slot: &str) -> Result<Value> {
    ensure!(
        std::fs::metadata(file)?.len() <= 3_000_000,
        "Client icon exceeds 3000000 bytes"
    );
    let bytes = std::fs::read(file)?;
    let format = image::guess_format(&bytes)?;
    let img = image::load_from_memory_with_format(&bytes, format)?;
    match slot {
        "shortcut" => ensure!(
            format == image::ImageFormat::Png
                && img.width() == img.height()
                && matches!(img.width(), 256 | 512),
            "Shortcut adapter requires 256x256 or 512x512 PNG"
        ),
        "app" => ensure!(
            format == image::ImageFormat::Jpeg && img.width() == 184 && img.height() == 184,
            "App icon requires 184x184 JPEG"
        ),
        _ => anyhow::bail!("Use shortcut or app slot"),
    }
    Ok(
        json!({"width":img.width(),"height":img.height(),"bytes":bytes.len(),"format":format!("{format:?}")}),
    )
}

fn asset_url(app: u32, raw: &str) -> Result<reqwest::Url> {
    let u = reqwest::Url::parse(raw)?;
    let proxy = u.host_str() == Some("partner.steamgames.com")
        && u.path()
            .starts_with(&format!("/gfxproxy/appgfx/apps/{app}/"));
    let cdn = matches!(
        u.host_str(),
        Some("shared.fastly.steamstatic.com" | "shared.akamai.steamstatic.com")
    ) && u
        .path()
        .starts_with(&format!("/community_assets/images/apps/{app}/"));
    let avatar = matches!(
        u.host_str(),
        Some("avatars.fastly.steamstatic.com" | "avatars.akamai.steamstatic.com")
    );
    ensure!(
        u.scheme() == "https"
            && (proxy || avatar || cdn)
            && u.username().is_empty()
            && u.password().is_none()
            && u.query().is_none()
            && u.fragment().is_none(),
        "Unrecognized client icon URL"
    );
    Ok(u)
}

async fn download(driver: &WebDriver, app: u32, url: &str, path: &Path) -> Result<()> {
    identity(driver, app).await?;
    let mut u = asset_url(app, url)?;
    if u.host_str() == Some("partner.steamgames.com") {
        let filename = u
            .path_segments()
            .and_then(|mut p| p.next_back())
            .context("Missing icon filename")?;
        u = asset_url(
            app,
            &format!(
                "https://shared.fastly.steamstatic.com/community_assets/images/apps/{app}/{filename}"
            ),
        )?;
    }
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(30))
        .build()?;
    let mut response = client.get(u).send().await?.error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        ensure!(
            bytes.len() + chunk.len() <= 10_000_000,
            "Image exceeds 10 MB"
        );
        bytes.extend_from_slice(&chunk);
    }
    ensure!(!bytes.is_empty(), "Empty image backup");
    std::fs::write(path, bytes)?;
    Ok(())
}

fn comparable(images: &Value) -> Value {
    let mut images = images.clone();
    if let Some(raw) = images["#appIco"].as_str()
        && let Ok(u) = reqwest::Url::parse(raw)
        && let Some(file) = u.path_segments().and_then(|mut p| p.next_back())
    {
        // The callback uses the CDN; reload uses Steam's authenticated gfx proxy.
        images["#appIco"] = json!(file);
    }
    images
}

fn verify(before: &Value, after: &Value, slot: &str, preview: &str) -> Result<()> {
    ensure!(!preview.is_empty(), "Missing uploaded preview URL");
    let mut expected = before.clone();
    if slot == "shortcut" {
        expected["#appIco"] = json!(preview);
    } else {
        // Steam generates three sizes for the separately supplied App Icon.
        for key in ["#appIcon", "#appIconMedium", "#appIconFull"] {
            ensure!(
                after[key].as_str().is_some_and(|s| !s.is_empty()),
                "Missing app icon size"
            );
            expected[key] = after[key].clone();
        }
        ensure!(
            after["#appIconFull"] == preview,
            "App preview did not persist"
        );
    }
    ensure!(
        comparable(&expected) == comparable(after),
        "Client image readback mismatch or unrelated icon changed"
    );
    Ok(())
}

pub async fn upload(
    driver: &WebDriver,
    app: u32,
    slot: &str,
    file: &Path,
    attempted: &mut bool,
) -> Result<Value> {
    let file: PathBuf = if let Ok(rest) = file.strip_prefix("~") {
        dirs::home_dir()
            .context("Missing home directory")?
            .join(rest)
    } else {
        file.to_path_buf()
    };
    let file = file.canonicalize()?;
    let validation = validate(&file, slot)?;
    page(driver, app).await?;
    let before = snapshot(driver, app).await?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dir = crate::paths::root()?
        .join("apps")
        .join(app.to_string())
        .join("client-image-backups")
        .join(stamp.to_string());
    crate::paths::private_dir(&dir)?;
    std::fs::write(
        dir.join("before.json"),
        serde_json::to_vec_pretty(
            &json!({"app_id":app,"images":before,"slot":slot,"file":file,"validation":validation}),
        )?,
    )?;
    for (key, url) in before.as_object().context("Invalid image snapshot")? {
        download(
            driver,
            app,
            url.as_str().context("Invalid image URL")?,
            &dir.join(format!("before-{}.image", key.trim_start_matches('#'))),
        )
        .await?;
    }
    let copy = dir.join(if slot == "shortcut" {
        "upload.png"
    } else {
        "upload.jpg"
    });
    std::fs::copy(file, &copy)?;
    validate(&copy, slot)?;
    let p = recipe()?;
    let f = form(driver, app, slot).await?;
    if slot == "shortcut" {
        let c = f.find(By::Css(&p.convert)).await?;
        if c.is_selected().await? {
            c.click().await?;
        }
        ensure!(
            !c.is_selected().await?,
            "Could not disable automatic app icon conversion"
        );
    }
    f.find(By::Css(&p.file))
        .await?
        .send_keys(copy.to_str().context("Invalid file path")?)
        .await?;
    form(driver, app, slot).await?;
    driver.execute(r#"
      const fn=arguments[0],original=window[fn];window.__steamprojectClientUpload=null;
      window[fn]=function(raw){window[fn]=original;
        try{const r=JSON.parse(raw);window.__steamprojectClientUpload={success:r.success,message:r.message,images:r.images};}
        catch(e){window.__steamprojectClientUpload={success:false,message:'Invalid upload response'};}
        return original.apply(this,arguments);
      };
    "#,vec![json!(p.callback)]).await?;
    crate::recording::checkpoint(driver, app, "client-icon-selected").await?;
    crate::recording::event(
        "client.icon.upload.begin",
        json!({"slot":slot,"backup":dir}),
    )?;
    *attempted = true;
    f.find(By::Css(&p.submit)).await?.click().await?;
    let mut ack = Value::Null;
    for _ in 0..300 {
        ack = driver
            .execute("return window.__steamprojectClientUpload", vec![])
            .await?
            .json()
            .clone();
        if !ack.is_null() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    std::fs::write(
        dir.join("upload-response.json"),
        serde_json::to_vec_pretty(&ack)?,
    )?;
    ensure!(
        ack["success"] == true || ack["success"] == 1,
        "Upload not acknowledged; inspect current images and backup before retrying"
    );
    identity(driver, app).await?;
    let preview = crate::templates::unique(driver, &p.slots[slot].preview)
        .await?
        .attr("src")
        .await?
        .context("Missing uploaded image")?;
    asset_url(app, &preview)?;
    let preview_snapshot = snapshot(driver, app).await?;
    verify(&before, &preview_snapshot, slot, &preview)?;
    driver.refresh().await?;
    identity(driver, app).await?;
    let after = snapshot(driver, app).await?;
    std::fs::write(
        dir.join("after.json"),
        serde_json::to_vec_pretty(&json!({"app_id":app,"images":after}))?,
    )?;
    verify(&before, &after, slot, &preview)?;
    ensure!(
        comparable(&after) == comparable(&preview_snapshot),
        "Generated icon sizes did not persist after reload"
    );
    download(driver, app, &preview, &dir.join("after-icon.image")).await?;
    if slot == "app" {
        validate(&dir.join("after-icon.image"), "app")?;
    } else {
        let saved = image::load_from_memory(&std::fs::read(dir.join("after-icon.image"))?)?;
        ensure!(
            saved.width() == saved.height() && matches!(saved.width(), 256 | 512),
            "Invalid saved ICO dimensions"
        );
        let source = image::open(&copy)?;
        if saved.dimensions() == source.dimensions() {
            ensure!(
                saved.to_rgba8() == source.to_rgba8(),
                "Saved shortcut pixels differ from supplied image"
            );
        }
    }
    crate::recording::checkpoint(driver, app, "client-icon-verified").await?;
    crate::recording::event(
        "client.icon.upload.verified",
        json!({"slot":slot,"backup":dir}),
    )?;
    Ok(
        json!({"uploaded":true,"saved":true,"verified_after_reload":true,"published":false,"slot":slot,"url":preview,"backup":dir}),
    )
}

pub async fn smoke(driver: &WebDriver) -> Result<()> {
    driver
        .goto("data:text/html,<title>Client image fixture</title>")
        .await?;
    driver.execute(r#"
      window.ImageUploadCallback=function(){};
      for(const [id,kind,accept] of [
        ['client_icon_upload_form','clienticon','.png,.ico,image/x-icon'],
        ['icon_upload_form','icon','.png,.jpg,.jpeg,image/png,image/jpeg']]) {
        const f=document.createElement('form');f.id=id;f.action='https://partner.steamgames.com/images/upload';f.method='POST';f.enctype='multipart/form-data';
        f.setAttribute('onsubmit',"return AIM.submit(this, {'onComplete' : ImageUploadCallback});");
        for(const [name,value] of [['appID','42'],['requestType',kind],['sessionid','fixture-private'],['MAX_FILE_SIZE','3000000']]) {
          const e=document.createElement('input');e.type='hidden';e.name=name;e.value=value;f.append(e);
        }
        const e=document.createElement('input');e.type='file';e.name='image';e.accept=accept;f.append(e);
        f.insertAdjacentHTML('beforeend',"<input type='submit' value='Upload'>");
        if(kind==='clienticon')f.insertAdjacentHTML('beforeend',"<input type='checkbox' id='addappicon' name='addappicon' value='1' checked>");
        document.body.append(f);
      }
    "#,vec![]).await?;
    for slot in ["shortcut", "app"] {
        let f = checked_form(driver, 42, slot).await?;
        let path = crate::paths::runtime()?.join(if slot == "shortcut" {
            "fixture-shortcut.png"
        } else {
            "fixture-app.jpg"
        });
        if slot == "shortcut" {
            image::DynamicImage::new_rgba8(256, 256).save(&path)?;
        } else {
            image::DynamicImage::new_rgb8(184, 184).save(&path)?;
        }
        validate(&path, slot)?;
        f.find(By::Css(&recipe()?.file))
            .await?
            .send_keys(path.to_str().context("Invalid fixture path")?)
            .await?;
        ensure!(
            checked_form(driver, 43, slot).await.is_err(),
            "Client adapter accepted another AppID"
        );
        driver
            .execute(
                "arguments[0].action='https://example.invalid/images/upload'",
                vec![f.to_json()?],
            )
            .await?;
        ensure!(
            checked_form(driver, 42, slot).await.is_err(),
            "Client adapter accepted another upload origin"
        );
        driver.execute("arguments[0].action='https://partner.steamgames.com/images/upload';arguments[0].querySelector('input[type=file]').type='text'",vec![f.to_json()?]).await?;
        ensure!(
            checked_form(driver, 42, slot).await.is_err(),
            "Client adapter accepted changed file type"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_unrelated_icons() {
        let before =
            json!({"#appIco":"old","#appIcon":"s","#appIconMedium":"m","#appIconFull":"f"});
        let mut after = before.clone();
        after["#appIco"] = json!("new");
        assert!(verify(&before, &after, "shortcut", "new").is_ok());
        after["#appIcon"] = json!("unexpected");
        assert!(verify(&before, &after, "shortcut", "new").is_err());
        assert!(
            asset_url(
                42,
                "https://partner.steamgames.com/gfxproxy/appgfx/apps/43/a.ico"
            )
            .is_err()
        );
        assert!(asset_url(42, "https://example.invalid/a.jpg").is_err());
    }
    #[test]
    fn rejects_client_recipe_drift() {
        let text = include_str!("../templates/store.toml");
        assert!(
            crate::templates::parse(&text.replace("#client_icon_upload_form", "#other_form"))
                .is_err()
        );
        assert!(
            crate::templates::parse(&text.replace(
                "path = \"/apps/clientimages/{app}\"",
                "path = \"/apps/publishing/{app}\""
            ))
            .is_err()
        );
    }
}
