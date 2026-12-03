use std::collections::BTreeSet;

use hue::api::{
    Device, DeviceArchetype, DeviceProductData, Entertainment, Metadata, RType, Resource,
};
use z2m::api::IeeeAddress;

use crate::common::fixture::{
    self, FixtureDevice, FixtureGroup, Z2mDeviceFixture, Z2mFixture, Z2mGroupFixture,
};
use crate::common::{TestBridge, TestResult};

pub mod common;

/// A light that is in the device database (a Hue Flux lightstrip)
const STRIP: FixtureDevice = FixtureDevice {
    id: 1,
    friendly_name: "strip",
};

const ROOM: FixtureGroup = FixtureGroup {
    id: 1,
    friendly_name: "living_room",
};

fn strip() -> Z2mDeviceFixture {
    fixture::hue::flux_lightstrip(&STRIP)
}

#[tokio::test]
async fn devices_saved_with_an_old_icon_are_refreshed() -> TestResult<()> {
    // a device that an earlier version saved with the generic icon
    let ieee: IeeeAddress = serde_json::from_str(&format!("\"{}\"", STRIP.ieee_address()))?;
    let device_link = RType::Device.deterministic(&ieee);
    let light_link = RType::Light.deterministic(&ieee);

    let mut bridge = TestBridge::start_with_seed(
        Z2mFixture::new()
            .with_device(strip())
            .with_group(Z2mGroupFixture::new(&ROOM).with_member(&strip()))
            .into_state(),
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
                metadata: Metadata::new(DeviceArchetype::UnknownArchetype, "strip"),
                services: BTreeSet::from([light_link]),
                identify: None,
                usertest: None,
            };
            resources.add(&device_link, Resource::Device(device))?;
            Ok(())
        },
    )
    .await?;
    // the room is added after the lights, so the lights have been imported
    bridge.wait_for_room(&ROOM).await?;

    let devices = bridge
        .hue_client
        .get_resources::<Device>(RType::Device)
        .await?;
    let device = devices
        .iter()
        .find(|device| device.metadata.name == "strip")
        .expect("the device is there");
    assert_ne!(device.product_data.model_id, "old");
    assert_eq!(
        device.product_data.product_archetype,
        DeviceArchetype::HueLightstrip
    );
    assert_eq!(device.metadata.archetype, DeviceArchetype::HueLightstrip);

    Ok(())
}

#[tokio::test]
async fn saved_entertainment_proxy_flag_is_refreshed() -> TestResult<()> {
    let ieee: IeeeAddress = serde_json::from_str(&format!("\"{}\"", STRIP.ieee_address()))?;
    let device_link = RType::Device.deterministic(&ieee);
    let enttm_link = RType::Entertainment.deterministic(&ieee);

    let mut bridge = TestBridge::start_with_seed(
        Z2mFixture::new()
            .with_device(strip())
            .with_group(Z2mGroupFixture::new(&ROOM).with_member(&strip()))
            .into_state(),
        |resources| {
            // saved while the flag was wrong (the strip can be a proxy)
            let enttm = Entertainment {
                equalizer: true,
                owner: device_link,
                proxy: false,
                renderer: true,
                max_streams: None,
                renderer_reference: None,
                segments: None,
            };
            resources.add(&enttm_link, Resource::Entertainment(enttm))?;
            Ok(())
        },
    )
    .await?;
    bridge.wait_for_room(&ROOM).await?;

    let entertainments = bridge
        .hue_client
        .get_resources::<Entertainment>(RType::Entertainment)
        .await?;
    let enttm = entertainments
        .iter()
        .find(|e| e.owner == device_link)
        .expect("the entertainment service is there");
    assert!(enttm.proxy);

    Ok(())
}
