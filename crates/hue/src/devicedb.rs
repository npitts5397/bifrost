use std::collections::BTreeMap;
use std::sync::LazyLock;

use crate::api::{DeviceArchetype, DeviceProductData};
use crate::gradient::{
    GRADIENT_929004610402, GRADIENT_LCX001, GRADIENT_LCX002, GRADIENT_LCX003, GRADIENT_LCX005,
    GRADIENT_SIGNE, GradientProductData,
};

// This file contains discovered product data from multiple sources,
// including data samples from the community, and various open source or public
// domain examples, including:
//
//  - https://github.com/niomwungeri-fabrice/hue-v2-api
//
// This file is a best-effort attempt to gather a database of product data, to
// provide more realistic API data, even when certain information is not
// available from the backend (zigbee2mqtt).

#[derive(Debug, Clone)]
pub struct SimpleProductData<'a> {
    pub model_id: Option<&'a str>,
    pub manufacturer_name: &'a str,
    pub product_name: &'a str,
    pub product_archetype: DeviceArchetype,
    pub hardware_platform_type: Option<&'a str>,
    pub gradient: Option<GradientProductData>,
    /// Whether the light can be used as an entertainment stream proxy. `None`
    /// means unknown, and the light is treated as a proxy.
    pub proxy: Option<bool>,
}

impl<'a> SimpleProductData<'a> {
    /// helper function to construct signify devices, for which we do not know
    /// the hardware platform type
    #[must_use]
    pub const fn signify_generic(
        product_name: &'a str,
        product_archetype: DeviceArchetype,
    ) -> Self {
        Self {
            model_id: None,
            manufacturer_name: DeviceProductData::SIGNIFY_MANUFACTURER_NAME,
            product_name,
            product_archetype,
            hardware_platform_type: None,
            gradient: None,
            proxy: None,
        }
    }

    /// helper function to construct signify devices
    #[must_use]
    pub const fn signify(
        product_name: &'a str,
        product_archetype: DeviceArchetype,
        hardware_platform_type: &'a str,
    ) -> Self {
        Self {
            model_id: None,
            manufacturer_name: DeviceProductData::SIGNIFY_MANUFACTURER_NAME,
            product_name,
            product_archetype,
            hardware_platform_type: Some(hardware_platform_type),
            gradient: None,
            proxy: None,
        }
    }

    #[must_use]
    pub fn with_proxy(self, proxy: bool) -> Self {
        Self {
            proxy: Some(proxy),
            ..self
        }
    }

    #[must_use]
    pub fn with_gradient(self, gradient: GradientProductData) -> Self {
        Self {
            gradient: Some(gradient),
            ..self
        }
    }
}

static PRODUCT_DATA: LazyLock<BTreeMap<&str, SimpleProductData>> = LazyLock::new(make_product_data);

#[cfg_attr(coverage_nightly, coverage(off))]
fn make_product_data() -> BTreeMap<&'static str, SimpleProductData<'static>> {
    // use shorter alias for better formatting
    #[allow(clippy::enum_glob_use)]
    use DeviceArchetype::*;
    use SimpleProductData as SPD;

    maplit::btreemap! {
        "915005987201" => SPD::signify("Signe gradient floor", HueSigne, "100b-118").with_gradient(GRADIENT_SIGNE.clone()),
        "915005987601" => SPD::signify("Signe gradient floor", HueSigne, "100b-118").with_gradient(GRADIENT_SIGNE.clone()).with_proxy(true),
        "LCA003" => SPD::signify("Hue color lamp", SultanBulb, "100b-114").with_proxy(true),
        "LCA009" => SPD::signify("Hue color lamp", SultanBulb, "100b-114").with_proxy(true),
        "LCD006" => SPD::signify("Hue color downlight", RecessedCeiling, "100b-114").with_proxy(true),
        "LCE001" => SPD::signify("Hue color candle", CandleBulb, "100b-114").with_proxy(true),
        "LCT024" => SPD::signify("Hue play", HuePlay, "100b-10e").with_proxy(true),
        "929003736601_01" => SPD::signify("Hue Datura bottom", CeilingRound, "100b-11f").with_proxy(true),
        "929003736601_02" => SPD::signify("Hue Datura top", CeilingRound, "100b-11f").with_proxy(true),
        "929003053301_01" => SPD::signify("Hue Ensis up", PendantLong, "100b-11f"),
        "929003053301_02" => SPD::signify("Hue Ensis down", PendantLong, "100b-11f"),
        "929004610402" => SPD::signify("Hue Flux strip light", HueLightstrip, "100b-118").with_gradient(GRADIENT_929004610402.clone()),
        "LCA001" => SPD::signify("Hue color lamp", SultanBulb, "100b-112"),
        "LCA005" => SPD::signify("Hue color lamp", SultanBulb, "100b-114").with_proxy(true),
        "LCA007" => SPD::signify("Hue color lamp", SultanBulb, "100b-114").with_proxy(true),
        "LCA014" => SPD::signify("Hue color lamp", SultanBulb, "100b-129"),
        "LCA015" => SPD::signify("Hue color lamp", SultanBulb, "100b-129").with_proxy(true),
        "LCB001" => SPD::signify("Hue color downlight", FloodBulb, "100b-112").with_proxy(true),
        "LCB002" => SPD::signify("Hue color downlight", RecessedCeiling, "100b-114"),
        "LCD007" => SPD::signify("Hue color downlight", RecessedCeiling, "100b-114"),
        "LCE002" => SPD::signify("Hue color candle", CandleBulb, "100b-114"),
        "LCG002" => SPD::signify("Hue color spot", SpotBulb, "100b-114"),
        "LCT007" => SPD::signify("Hue color lamp", SultanBulb, "100b-104"),
        "LCT014" => SPD::signify("Hue color lamp", SultanBulb, "100b-10c"),
        "LCT015" => SPD::signify("Hue color lamp", SultanBulb, "100b-10c"),
        "LCT016" => SPD::signify("Hue color lamp", SultanBulb, "100b-10c").with_proxy(true),
        "LCX001" => SPD::signify("Hue play gradient lightstrip", HueLightstripTv, "100b-118").with_gradient(GRADIENT_LCX001.clone()),
        "LCX002" => SPD::signify("Hue play gradient lightstrip", HueLightstripTv, "100b-118").with_gradient(GRADIENT_LCX002.clone()),
        "LCX003" => SPD::signify("Hue play gradient lightstrip", HueLightstripTv, "100b-118").with_gradient(GRADIENT_LCX003.clone()).with_proxy(true),
        "LCX005" => SPD::signify("Hue play gradient lightstrip", HueLightstripPc, "100b-118").with_gradient(GRADIENT_LCX005.clone()),
        "LCX006" => SPD::signify("Hue play gradient lightstrip", HueLightstripPc, "100b-118").with_gradient(GRADIENT_LCX005.clone()),
        "LCX007" => SPD::signify("Hue play gradient lightstrip", HueLightstripPc, "100b-118").with_gradient(GRADIENT_LCX005.clone()),
        // A first generation Hue bloom: the real bridge does not allow it as a stream proxy
        "LLC011" => SPD::signify("Hue bloom", HueBloom, "100b-103").with_proxy(false),
        "LLC020" => SPD::signify("Hue go", HueGo, "100b-108"),
        "LOM001" => SPD::signify("Hue Smart plug", Plug, "100b-115"),
        "LST002" => SPD::signify("Hue lightstrip plus", HueLightstrip, "100b-10f"),
        "LTO001" => SPD::signify("Hue filament bulb", VintageBulb, "100b-114"),
        "LTW004" => SPD::signify("Hue ambiance lamp", SultanBulb, "100b-104"),
        "LTW015" => SPD::signify("Hue ambiance lamp", SultanBulb, "100b-10c"),
        "LTV004" => SPD::signify("Hue filament bulb", VintageBulb, "100b-114"),
        "LWA003" => SPD::signify("Hue white lamp", SultanBulb, "100b-114"),
        "LWA029" => SPD::signify("Hue white lamp", SultanBulb, "100b-114"),
        "LWB014" => SPD::signify("Hue white lamp", ClassicBulb, "100b-10c"),
        "RDM002" => SPD::signify("Hue tap dial switch", UnknownArchetype, "100b-121"),
        "RWL021" => SPD::signify("Hue dimmer switch", UnknownArchetype, "100b-109"),
        "RWL022" => SPD::signify("Hue dimmer switch", UnknownArchetype, "100b-119"),
        "SML001" => SPD::signify("Hue motion sensor", UnknownArchetype, "100b-10d"),
        "SML002" => SPD::signify("Hue outdoor motion sensor", UnknownArchetype, "100b-10d"),
        "SML003" => SPD::signify("Hue motion sensor", UnknownArchetype, "100b-11b"),

        "Z3-1BRL" => SPD {
            model_id: None,
            manufacturer_name: "Lutron",
            product_name: "Lutron Aurora",
            product_archetype: UnknownArchetype,
            hardware_platform_type: Some("1144-0"),
            gradient: None,
            proxy: None,
        },
        "GreenPower_2" => SPD {
            model_id: Some("FOHSWITCH"),
            manufacturer_name: "PhilipsFoH",
            product_name: "Works with Hue Switch",
            product_archetype: UnknownArchetype,
            hardware_platform_type: None,
            gradient: None,
            proxy: None,
        },
    }
}

#[must_use]
pub fn product_data(model_id: &str) -> Option<SimpleProductData<'static>> {
    PRODUCT_DATA.get(model_id).cloned()
}

#[must_use]
pub fn product_archetype(model_id: &str) -> Option<DeviceArchetype> {
    product_data(model_id).map(|pd| pd.product_archetype)
}

#[must_use]
pub fn hardware_platform_type(model_id: &str) -> Option<&'static str> {
    product_data(model_id).and_then(|pd| pd.hardware_platform_type)
}

/// Whether a light can be the proxy of an entertainment stream. Lights that are not
/// in the database (or have no data) are assumed to be able to.
#[must_use]
pub fn entertainment_proxy(model_id: &str) -> bool {
    product_data(model_id)
        .and_then(|pd| pd.proxy)
        .unwrap_or(true)
}

#[must_use]
pub fn gradient_product_data(model_id: &str) -> GradientProductData {
    product_data(model_id)
        .and_then(|pd| pd.gradient)
        .unwrap_or_else(|| GRADIENT_929004610402.clone())
}

#[cfg(test)]
mod tests {
    use crate::api::{DeviceArchetype, OrderType, OrientationType};
    use crate::devicedb::{
        entertainment_proxy, gradient_product_data, hardware_platform_type, product_archetype,
        product_data,
    };

    #[test]
    fn lookup_spf() {
        assert!(product_data("LCX001").is_some());
    }

    #[test]
    fn lookup_archetype() {
        assert_eq!(
            product_archetype("LCX001").unwrap(),
            DeviceArchetype::HueLightstripTv
        );
    }

    #[test]
    fn lookup_platform_type() {
        assert_eq!(hardware_platform_type("LCX001").unwrap(), "100b-118",);
    }

    fn segments(model_id: &str) -> Vec<(u32, u32)> {
        gradient_product_data(model_id)
            .entertainment_segments
            .iter()
            .map(|seg| (seg.start, seg.length))
            .collect()
    }

    // Values read from a real Hue bridge
    #[test]
    fn signe_segments() {
        for model in ["915005987201", "915005987601"] {
            let grad = gradient_product_data(model);
            assert_eq!(grad.pixel_count, 10, "{model}");
            assert_eq!(grad.points_capable, 5, "{model}");
            assert_eq!(
                segments(model),
                [(0, 1), (1, 1), (2, 2), (4, 2), (6, 2), (8, 1), (9, 1)],
                "{model}"
            );
        }
    }

    #[test]
    fn signe_product_data() {
        for model in ["915005987201", "915005987601"] {
            assert_eq!(product_archetype(model), Some(DeviceArchetype::HueSigne));
            assert_eq!(hardware_platform_type(model), Some("100b-118"));
        }
    }

    // Values read from a real Hue bridge
    #[test]
    fn lcx003_segments() {
        assert_eq!(gradient_product_data("LCX003").pixel_count, 24);
        assert_eq!(
            segments("LCX003"),
            [(0, 2), (2, 3), (5, 5), (10, 4), (14, 5), (19, 3), (22, 2)]
        );
    }

    #[test]
    fn segments_cover_all_pixels_without_overlap() {
        for model in ["LCX003", "915005987201", "915005987601"] {
            let mut next = 0;
            for (start, length) in segments(model) {
                assert_eq!(start, next, "{model}");
                next = start + length;
            }
            assert_eq!(next, gradient_product_data(model).pixel_count, "{model}");
        }
    }

    #[test]
    fn unknown_models_have_no_platform_type() {
        assert_eq!(hardware_platform_type("does-not-exist"), None);
    }

    // Values read from a real Hue bridge
    #[test]
    fn lights_from_a_real_hue_bridge() {
        for (model, name, archetype, platform) in [
            (
                "LCA003",
                "Hue color lamp",
                DeviceArchetype::SultanBulb,
                "100b-114",
            ),
            (
                "LCA005",
                "Hue color lamp",
                DeviceArchetype::SultanBulb,
                "100b-114",
            ),
            (
                "LCA007",
                "Hue color lamp",
                DeviceArchetype::SultanBulb,
                "100b-114",
            ),
            (
                "LCA009",
                "Hue color lamp",
                DeviceArchetype::SultanBulb,
                "100b-114",
            ),
            (
                "LCA015",
                "Hue color lamp",
                DeviceArchetype::SultanBulb,
                "100b-129",
            ),
            (
                "LCB001",
                "Hue color downlight",
                DeviceArchetype::FloodBulb,
                "100b-112",
            ),
            (
                "LCD006",
                "Hue color downlight",
                DeviceArchetype::RecessedCeiling,
                "100b-114",
            ),
            (
                "LCE001",
                "Hue color candle",
                DeviceArchetype::CandleBulb,
                "100b-114",
            ),
            (
                "LCT016",
                "Hue color lamp",
                DeviceArchetype::SultanBulb,
                "100b-10c",
            ),
            ("LCT024", "Hue play", DeviceArchetype::HuePlay, "100b-10e"),
            ("LLC011", "Hue bloom", DeviceArchetype::HueBloom, "100b-103"),
            (
                "929003736601_01",
                "Hue Datura bottom",
                DeviceArchetype::CeilingRound,
                "100b-11f",
            ),
            (
                "929003736601_02",
                "Hue Datura top",
                DeviceArchetype::CeilingRound,
                "100b-11f",
            ),
        ] {
            let data = product_data(model).unwrap_or_else(|| panic!("{model} is missing"));
            assert_eq!(data.product_name, name, "{model}");
            assert_eq!(data.product_archetype, archetype, "{model}");
            assert_eq!(data.hardware_platform_type, Some(platform), "{model}");
        }
    }

    // Values read from a real Hue bridge: only the first generation bloom is not
    // allowed to be a stream proxy
    #[test]
    fn entertainment_proxy_of_lights_from_a_real_hue_bridge() {
        assert!(!entertainment_proxy("LLC011"));
        for model in [
            "LCA003",
            "LCA005",
            "LCA007",
            "LCA009",
            "LCA015",
            "LCB001",
            "LCD006",
            "LCE001",
            "LCT016",
            "LCT024",
            "LCX003",
            "915005987601",
            "929003736601_01",
            "929003736601_02",
        ] {
            assert!(entertainment_proxy(model), "{model}");
        }
    }

    #[test]
    fn entertainment_proxy_defaults_to_true() {
        // lights that were not seen on a real Hue bridge, and unknown lights
        assert!(entertainment_proxy("LCX001"));
        assert!(entertainment_proxy("915005987201"));
        assert!(entertainment_proxy("does-not-exist"));
    }

    #[test]
    fn signe_orientation_is_fixed() {
        // as on a real Hue bridge, where the app offers no orientation options
        for model in ["915005987201", "915005987601"] {
            let config = gradient_product_data(model).content_configuration;
            assert_eq!(config.orientation, OrientationType::Vertical, "{model}");
            assert_eq!(config.order, OrderType::Forward, "{model}");
            assert!(!config.configurable, "{model}");
        }
    }

    #[test]
    fn other_gradient_lights_stay_configurable() {
        let config = gradient_product_data("LCX003").content_configuration;
        assert_eq!(config.orientation, OrientationType::Horizontal);
        assert!(config.configurable);
    }
}
