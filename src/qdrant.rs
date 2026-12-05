use anyhow::{Context, Result};
use qdrant_client::{
    Qdrant,
    qdrant::{PointStruct, vectors_config::Config, VectorParams, VectorsConfig, Distance, CreateCollectionBuilder, UpsertPointsBuilder, SearchPointsBuilder},
};
use std::collections::HashMap;

pub async fn get_client() -> Result<Qdrant> {
    let url = std::env::var("SOV_QDRANT_URL").unwrap_or_else(|_| "http://127.0.0.1:6334".to_string());
    let client = Qdrant::from_url(&url).build()?;
    Ok(client)
}

pub async fn upsert_vectors(collection_name: &str, vector: Vec<f32>, payload_json: serde_json::Value) -> Result<()> {
    let client = get_client().await?;
    
    // Ensure collection exists
    if !client.collection_exists(collection_name).await? {
        println!("Creating new Qdrant collection: {}", collection_name);
        client.create_collection(
            CreateCollectionBuilder::new(collection_name)
                .vectors_config(VectorsConfig {
                    config: Some(Config::Params(VectorParams {
                        size: vector.len() as u64,
                        distance: Distance::Cosine.into(),
                        ..Default::default()
                    })),
                })
        ).await.context("Failed to create collection")?;
    }

    // Convert serde_json::Value payload to Qdrant Payload
    let mut payload: HashMap<String, qdrant_client::qdrant::Value> = HashMap::new();
    if let serde_json::Value::Object(map) = payload_json {
        for (k, v) in map {
            if let serde_json::Value::String(s) = v {
                payload.insert(k, s.into());
            } else if let serde_json::Value::Number(n) = v {
                if let Some(f) = n.as_f64() {
                    payload.insert(k, f.into());
                } else if let Some(i) = n.as_i64() {
                    payload.insert(k, i.into());
                }
            }
        }
    }

    let point_id = uuid::Uuid::new_v4().to_string();
    let point = PointStruct::new(point_id, vector, payload);
    
    client.upsert_points(UpsertPointsBuilder::new(collection_name, vec![point])).await?;
    println!("✅ Upserted vector to Qdrant collection {}", collection_name);
    
    Ok(())
}

pub async fn search_vectors(collection_name: &str, query_vector: Vec<f32>, limit: u64) -> Result<Vec<serde_json::Value>> {
    let client = get_client().await?;
    
    if !client.collection_exists(collection_name).await? {
        return Ok(vec![]);
    }

    let search_result = client.search_points(
        SearchPointsBuilder::new(collection_name, query_vector, limit)
            .with_payload(true)
    ).await?;

    let mut results = Vec::new();
    for point in search_result.result {
        let mut map = serde_json::Map::new();
        for (k, v) in point.payload {
            if let Some(val) = v.kind {
                match val {
                    qdrant_client::qdrant::value::Kind::StringValue(s) => { map.insert(k, serde_json::Value::String(s)); }
                    qdrant_client::qdrant::value::Kind::IntegerValue(i) => { map.insert(k, serde_json::Value::Number(i.into())); }
                    qdrant_client::qdrant::value::Kind::DoubleValue(f) => {
                        if let Some(num) = serde_json::Number::from_f64(f) {
                            map.insert(k, serde_json::Value::Number(num));
                        }
                    }
                    _ => {}
                }
            }
        }
        results.push(serde_json::Value::Object(map));
    }

    Ok(results)
}

pub async fn delete_vectors(collection_name: &str, mem_id: &str) -> Result<()> {
    use qdrant_client::qdrant::{Filter, Condition, condition::ConditionOneOf, FieldCondition, Match, r#match::MatchValue};

    let client = get_client().await?;
    
    if !client.collection_exists(collection_name).await? {
        return Ok(());
    }

    let filter = Filter {
        must: vec![Condition {
            condition_one_of: Some(ConditionOneOf::Field(FieldCondition {
                key: "mem_id".to_string(),
                r#match: Some(Match {
                    match_value: Some(MatchValue::Keyword(mem_id.to_string())),
                }),
                ..Default::default()
            })),
        }],
        ..Default::default()
    };

    client.delete_points(qdrant_client::qdrant::DeletePointsBuilder::new(collection_name).points(filter)).await?;
    println!("🗑️ Deleted vector(s) from Qdrant collection {} with mem_id {}", collection_name, mem_id);
    Ok(())
}
