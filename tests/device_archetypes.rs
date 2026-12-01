use std::collections::{BTreeMap, BTreeSet};

use hue::api::{Device, DeviceArchetype, DeviceProductData, Light, Metadata, RType, Resource};
use serde_json::{Value, json};
use z2m::api::IeeeAddress;

use crate::common::fixture::{
    self, FixtureDevice, FixtureGroup, Z2mDeviceFixture, Z2mFixture, Z2mGroupFixture,
};
use crate::common::{TestBridge, TestResult};

pub mod common;

/// A Hue light that Bifrost has no database entry for
const HUE_LAMP: FixtureDevice = FixtureDevice {
    id: 1,
    friendly_name: "hue_lamp",
};

/// A light that is not made by Hue
const OTHER_LAMP: FixtureDevice = FixtureDevice {
    id: 3,
    friendly_name: "other_lamp",
};

const ROOM: FixtureGroup = FixtureGroup {
    id: 1,
    friendly_name: "living_room",
};

fn hue_lamp() -> Z2mDeviceFixture {
    fixture::hue::white_ambience(&HUE_LAMP)
}

fn other_lamp() -> Z2mDeviceFixture {
    fixture::ikea::tradfri_color(&OTHER_LAMP)
}

fn z2m_state() -> BTreeMap<String, Value> {
    Z2mFixture::new()
        .with_device(hue_lamp())
        .with_device(other_lamp())
        .with_group(
            Z2mGroupFixture::new(&ROOM)
                .with_member(&hue_lamp())
                .with_member(&other_lamp()),
        )
        .into_state()
}
#[tokio::test]
async fn the_archetype_of_a_device_can_be_configured_by_name() -> TestResult<()> {
    let mut bridge = TestBridge::start_with_z2m_config(
        z2m_state(),
        json!({ "device_archetypes": { "hue_lamp": "hue_signe" } }),
    )
    .await?;

    let device = bridge.wait_for_device(HUE_LAMP).await?;
    let Resource::Device(device) = &device.obj else {
        panic!("expected a device");
    };
    assert_eq!(
        device.product_data.product_archetype,
        DeviceArchetype::HueSigne
    );

    let lights = bridge
        .hue_client
        .get_resources::<Box<Light>>(RType::Light)
        .await?;
    let light = lights
        .iter()
        .find(|light| light.metadata.name == "hue_lamp")
        .expect("the light is there");
    assert_eq!(light.metadata.archetype, DeviceArchetype::HueSigne);

    Ok(())
}

#[tokio::test]
async fn the_archetype_of_a_device_can_be_configured_by_model() -> TestResult<()> {
    let mut bridge = TestBridge::start_with_z2m_config(
        z2m_state(),
        json!({ "device_archetypes": { "tradfri bulb e27 cws globe 806lm": "candle_bulb" } }),
    )
    .await?;

    let device = bridge.wait_for_device(OTHER_LAMP).await?;
    let Resource::Device(device) = &device.obj else {
        panic!("expected a device");
    };
    assert_eq!(
        device.product_data.product_archetype,
        DeviceArchetype::CandleBulb
    );

    Ok(())
}

#[tokio::test]
async fn unknown_hue_lights_get_an_archetype_from_their_description() -> TestResult<()> {
    let mut bridge = TestBridge::start(z2m_state()).await?;

    // the lamp is not in the database, but its description says it is a GU10 spot
    let device = bridge.wait_for_device(HUE_LAMP).await?;
    let Resource::Device(device) = &device.obj else {
        panic!("expected a device");
    };
    assert_eq!(
        device.product_data.product_archetype,
        DeviceArchetype::SpotBulb
    );

    Ok(())
}

#[tokio::test]
async fn devices_saved_with_an_old_icon_are_refreshed() -> TestResult<()> {
    // a device that an earlier version saved with the generic icon, for a
    // light that we know has the icon of a spot bulb
    let ieee: IeeeAddress = serde_json::from_str(&format!("\"{}\"", HUE_LAMP.ieee_address()))?;
    let device_link = RType::Device.deterministic(&ieee);
    let light_link = RType::Light.deterministic(&ieee);

    let mut bridge = TestBridge::start_with_seed_and_z2m_config(
        z2m_state(),
        |resources| {
            let device = Device {
                product_data: DeviceProductData {
                    model_id: "old".to_string(),
                    manufacturer_name: "old".to_string(),
                    product_name: "old".to_string(),
                    product_archetype: DeviceArchetype::UnknownArchetype,
                    certified: false,
                    software_version: "0.0.0".to_string(),
                    hardware_platform_type: None,
                },
                metadata: Metadata::new(DeviceArchetype::UnknownArchetype, "hue_lamp"),
                services: BTreeSet::from([light_link]),
                identify: None,
                usertest: None,
            };
            resources.add(&device_link, Resource::Device(device))?;
            Ok(())
        },
        json!({}),
    )
    .await?;
    bridge.wait_for_room(&ROOM).await?;

    let devices = bridge
        .hue_client
        .get_resources::<Device>(RType::Device)
        .await?;
    let device = devices
        .iter()
        .find(|device| device.metadata.name == "hue_lamp")
        .expect("the device is there");
    assert_ne!(device.product_data.model_id, "old");
    assert_eq!(
        device.product_data.product_archetype,
        DeviceArchetype::SpotBulb
    );
    assert_eq!(device.metadata.archetype, DeviceArchetype::SpotBulb);

    Ok(())
}
