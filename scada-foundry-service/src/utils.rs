use std::str::FromStr;

use der_parser::Oid;
use num_bigint::BigInt;
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub fn serialise_oid<S: Serializer>(value: &Oid<'static>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&value.to_id_string())
}

pub fn deserialise_oid<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Oid<'static>, D::Error> {
    let value = String::deserialize(deserializer)?;
    let oid_value = Oid::from_str(value.as_str()).map_err(|_| D::Error::custom(format!("Invalid Oid String {}", value)))?;
    Ok(oid_value)
}

pub fn serialise_bigint<S: Serializer>(val: &BigInt, serializer: S) -> Result<S::Ok, S::Error> {
    serde_json::Number::from_str(&val.to_string()).map_err(serde::ser::Error::custom)?.serialize(serializer)
}

pub fn deserialise_bigint<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BigInt, D::Error> {
    let value = serde_json::Number::deserialize(deserializer)?;
    let bigint_value = BigInt::from_str(value.as_str()).map_err(|_| D::Error::custom(format!("Invalid BigInt String {}", value)))?;
    Ok(bigint_value)
}
