use most_mod_fetch::model::{
    LocalizationsConfig, ModCatalog, ModConfiguration, ModEntry, ModFilter,
};

fn sample_entry(
    id: &str,
    category_path: &[&str],
    own_paths: &[&str],
    dependency_paths: &[&str],
) -> ModEntry {
    ModEntry {
        id: id.to_string(),
        category_path: category_path.iter().map(|s| s.to_string()).collect(),
        is_leaf: true,
        kind: None,
        own_paths: own_paths.iter().map(|s| s.to_string()).collect(),
        dependency_paths: dependency_paths.iter().map(|s| s.to_string()).collect(),
        patches: Vec::new(),
        author: Some("Tester".to_string()),
        preview: None,
        movie: None,
        url: None,
        localizations: Vec::new(),
    }
}

#[test]
fn mod_filter_includes_and_excludes_correctly() {
    let filter = ModFilter {
        categories: vec![
            "UI".to_string(),
            "Port".to_string(),
            "HudLib/HL_AttentionMarkers".to_string(),
        ],
        exclude_categories: vec!["Port/PM_Modified_Ports".to_string()],
        exclude_ids: vec!["HL_Banner".to_string()],
        exclude_path_contains: vec!["OT_Localization".to_string()],
    };

    let ui_mod = sample_entry("UI_Clock", &["UI", "Clocks"], &["UI/UI_Clock.zip"], &[]);
    let port_mod = sample_entry("PM_Banners", &["Port", "PM_Banners"], &["Port/PM_Banners.zip"], &[]);
    let excluded_port = sample_entry("PM_Port_Space", &["Port", "PM_Modified_Ports"], &["Port/Space.zip"], &[]);
    let hl_att = sample_entry("HL_Att_Red", &["HudLib", "HL_AttentionMarkers"], &["HudLib/Att.zip"], &[]);
    let hl_other = sample_entry("HL_Other", &["HudLib", "HL_Flags"], &["HudLib/Flags.zip"], &[]);
    let excluded_id = sample_entry("HL_Banner", &["UI"], &["UI/HL_Banner.zip"], &[]);
    let excluded_path = sample_entry("Loc_Ru", &["UI"], &["UI/OT_Localization_RU.zip"], &[]);

    assert!(filter.matches(&ui_mod));
    assert!(filter.matches(&port_mod));
    assert!(!filter.matches(&excluded_port));
    assert!(filter.matches(&hl_att));
    assert!(!filter.matches(&hl_other));
    assert!(!filter.matches(&excluded_id));
    assert!(!filter.matches(&excluded_path));
}

#[test]
fn mod_catalog_to_json_view_serializes_expected_fields() {
    let config_xml = r#"
<Configuration Version="26.12.0.0">
  <Items>
    <Item Name="UI">
      <Paths><Path>Dependencies/Deps_UI.mkmod.zip</Path></Paths>
      <Items>
        <Item Name="UI_TestMod">
          <Paths><Path>UI/UI_TestMod.zip</Path></Paths>
        </Item>
      </Items>
    </Item>
  </Items>
</Configuration>
"#;
    let loc_xml = r#"
<Configuration Version="26.12.0.0">
  <Items>
    <Item Name="UI_TestMod" Author="OpenKorabli" Url="https://example.com">
      <Localizations>
        <Localization Language="ru-RU" Name="Тестовый мод" />
      </Localizations>
    </Item>
  </Items>
</Configuration>
"#;

    let catalog = ModCatalog {
        version: "26.12.0.0".to_string(),
        cache_url: "https://dl-mk-mods-s3.lesta.ru/MOST/MK/ModsFiles/release/26.12.0_3/.Cache"
            .to_string(),
        configuration: quick_xml::de::from_str::<ModConfiguration>(config_xml).unwrap(),
        localizations: quick_xml::de::from_str::<LocalizationsConfig>(loc_xml).unwrap(),
    };

    let entry = catalog.find_mod("UI_TestMod").unwrap();
    let json_view = catalog.to_json_view(&entry, "ru-RU");
    let val = serde_json::to_value(&json_view).unwrap();
    assert_eq!(val["id"], "UI_TestMod");
    assert_eq!(val["name"], "Тестовый мод");
    assert_eq!(val["is_leaf"], true);
    assert_eq!(val["own_paths"][0], "UI/UI_TestMod.zip");
    assert_eq!(val["dependency_paths"][0], "Dependencies/Deps_UI.mkmod.zip");
    assert_eq!(
        val["own_urls"][0],
        "https://dl-mk-mods-s3.lesta.ru/MOST/MK/ModsFiles/release/26.12.0_3/.Cache/26.12.0.0/UI/UI_TestMod.zip"
    );
    assert_eq!(
        val["dependency_urls"][0],
        "https://dl-mk-mods-s3.lesta.ru/MOST/MK/ModsFiles/release/26.12.0_3/.Cache/26.12.0.0/Dependencies/Deps_UI.mkmod.zip"
    );
    assert_eq!(val["author"], "OpenKorabli");
    assert_eq!(val["url"], "https://example.com");
}
