use secret_service::{EncryptionType, SecretService};

const APPLICATION: &str = "Clarity";
const KEY_ATTRIBUTE: &str = "api-key";

pub async fn store_api_key(api_key: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let service = SecretService::connect(EncryptionType::Dh).await?;
    let collection = service.get_default_collection().await?;
    collection.unlock().await?;
    collection
        .create_item(
            "Clarity API key",
            std::collections::HashMap::from([
                ("application", APPLICATION),
                ("purpose", KEY_ATTRIBUTE),
            ]),
            api_key.as_bytes(),
            true,
            "text/plain",
        )
        .await?;
    Ok(())
}

pub async fn load_api_key() -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
    let service = SecretService::connect(EncryptionType::Dh).await?;
    let collection = service.get_default_collection().await?;
    collection.unlock().await?;
    let items = collection
        .search_items(std::collections::HashMap::from([
            ("application", APPLICATION),
            ("purpose", KEY_ATTRIBUTE),
        ]))
        .await?;
    let Some(item) = items.into_iter().next() else {
        return Ok(None);
    };
    let secret = item.get_secret().await?;
    Ok(Some(String::from_utf8(secret)?))
}

pub async fn delete_api_key() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let service = SecretService::connect(EncryptionType::Dh).await?;
    let collection = service.get_default_collection().await?;
    collection.unlock().await?;
    for item in collection
        .search_items(std::collections::HashMap::from([
            ("application", APPLICATION),
            ("purpose", KEY_ATTRIBUTE),
        ]))
        .await?
    {
        item.delete().await?;
    }
    Ok(())
}
