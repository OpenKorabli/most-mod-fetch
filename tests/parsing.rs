use most_mod_fetch::model::{
    CacheConfigurations, LocalizationsConfig, ModCatalog, ModConfiguration, MostConfigRoot,
};
use most_mod_fetch::{MostGame, MostModClient, KORABLI_CONFIG_URL, TANKI_CONFIG_URL};

#[test]
fn parse_most_configuration_selects_remote_cache() {
    let xml = r#"
<Most>
    <Configurations>
        <Configuration Version="3.2.1.0" Available="True">
            <Setup Url="https://dl-mk-mods-s3.lesta.ru/MOST/MK/Setup/release/korabli-3.2.1.0/Lesta.Most.Korabli.Setup.exe" Size="9410952"/>
            <Cache Url="https://dl-mk-mods-s3.lesta.ru/MOST/MK/ModsFiles/release/26.12.0_3/.Cache"/>
        </Configuration>
        <Configuration Version="LocalTest" Available="True">
            <Setup Version="3.2.1.0" Url="https://example.com/setup.exe" Size="123"/>
            <Cache Url="C:\Source\Test\.Cache"/>
        </Configuration>
    </Configurations>
</Most>
"#;
    let parsed: MostConfigRoot = quick_xml::de::from_str(xml).unwrap();
    let remote = parsed
        .configurations
        .items
        .into_iter()
        .find(|c| c.is_remote_available())
        .unwrap();
    assert_eq!(remote.version, "3.2.1.0");
    assert_eq!(
        remote.cache.unwrap().url,
        "https://dl-mk-mods-s3.lesta.ru/MOST/MK/ModsFiles/release/26.12.0_3/.Cache"
    );
}

#[test]
fn parse_cache_versions_and_pick_latest() {
    let xml = r#"
<?xml version="1.0"?>
<Configurations>
    <Configuration Version="Shared" Transactions="486"/>
    <Configuration Version="26.11.1.0" Transactions="519">
        <Releases><Release Realm="RU">2026-10-28T02:00:00Z</Release></Releases>
    </Configuration>
    <Configuration Version="26.12.0.0" Transactions="514">
        <Releases><Release Realm="RU">2026-12-01T02:00:00Z</Release></Releases>
    </Configuration>
</Configurations>
"#;
    let parsed: CacheConfigurations = quick_xml::de::from_str(xml).unwrap();
    assert_eq!(parsed.entries.len(), 3);
    assert_eq!(
        MostModClient::latest_game_version(&parsed.entries),
        Some("26.12.0.0")
    );
}

#[test]
fn flatten_mods_inherits_parent_dependencies_and_resolves_urls() {
    let config_xml = r#"
<?xml version="1.0"?>
<Configuration Version="26.12.0.0">
  <Items>
    <Item Name="Crosshair">
      <Items>
        <Item Name="CH_Dynamic">
          <Paths>
            <Path>Dependencies/Deps_UB2_CrosshairBinocular.mkmod.zip</Path>
          </Paths>
          <Items>
            <Item Name="CHD_BADoBEST_Smart_Horizon">
              <Paths>
                <Path>Crosshair/CH_Dynamic/CHD_BADoBEST_Smart_Horizon/CHD_BADoBEST_Smart_Horizon.zip</Path>
              </Paths>
              <Patches>
                <Patch>Crosshair/CH_Dynamic/CHD_BADoBEST_Smart_Horizon/CHD_BADoBEST_Smart_Horizon.patch</Patch>
              </Patches>
            </Item>
          </Items>
        </Item>
      </Items>
    </Item>
  </Items>
</Configuration>
"#;

    let loc_xml = r#"
<Configuration Version="26.12.0.0">
  <Items>
    <Item Name="CHD_BADoBEST_Smart_Horizon" Author="BADoBEST" Preview="Crosshair/CHD_BADoBEST_Smart_Horizon_2512.jpg" Movie="CHD_BADoBEST_Smart_Horizon.mp4">
      <Localizations>
        <Localization Language="ru-RU" Name="Smart Horizon" Description="Desc RU" />
        <Localization Language="be-BY" Name="Smart Horizon BY" Description="Desc BY" />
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

    let leaves = catalog.flatten_mods(true);
    assert_eq!(leaves.len(), 1);
    let m = &leaves[0];
    assert_eq!(m.id, "CHD_BADoBEST_Smart_Horizon");
    assert_eq!(m.category_path, vec!["Crosshair", "CH_Dynamic"]);
    assert_eq!(m.display_name("ru-RU"), "Smart Horizon");
    assert_eq!(m.author.as_deref(), Some("BADoBEST"));
    assert_eq!(
        m.all_paths(),
        vec![
            "Dependencies/Deps_UB2_CrosshairBinocular.mkmod.zip",
            "Crosshair/CH_Dynamic/CHD_BADoBEST_Smart_Horizon/CHD_BADoBEST_Smart_Horizon.zip",
        ]
    );
    assert_eq!(
        catalog.resolve_file_url(m.all_paths()[0]),
        "https://dl-mk-mods-s3.lesta.ru/MOST/MK/ModsFiles/release/26.12.0_3/.Cache/26.12.0.0/Dependencies/Deps_UB2_CrosshairBinocular.mkmod.zip"
    );
    assert_eq!(
        catalog.resolve_preview_url(m.preview_path("ru-RU").unwrap()),
        "https://dl-mk-mods-s3.lesta.ru/MOST/MK/ModsFiles/release/26.12.0_3/.Cache/Shared/Crosshair/CHD_BADoBEST_Smart_Horizon_2512.jpg"
    );
}

#[test]
fn parse_tanki_configuration_and_localization_preview() {
    assert_eq!(MostGame::Korabli.config_url(), KORABLI_CONFIG_URL);
    assert_eq!(MostGame::Tanki.config_url(), TANKI_CONFIG_URL);

    let tanki_most_xml = r#"
<Most>
    <Configurations>
        <Configuration Version="1.2.1.2" Available="True">
            <Setup Url="https://dl-mt-mods-s3.lesta.ru/MOST/MT/Setup/release/tanki-1.2.1.2/Lesta.Most.Tanki.Setup.exe" Size="37808136"/>
            <Cache Url="https://dl-mt-mods-s3.lesta.ru/MOST/MT/ModsFiles/release/1.47.0.0_2"/>
        </Configuration>
    </Configurations>
</Most>
"#;
    let parsed: MostConfigRoot = quick_xml::de::from_str(tanki_most_xml).unwrap();
    let remote = parsed
        .configurations
        .items
        .into_iter()
        .find(|c| c.is_remote_available())
        .unwrap();
    let cache_url = remote.cache.unwrap().url;
    assert_eq!(
        cache_url,
        "https://dl-mt-mods-s3.lesta.ru/MOST/MT/ModsFiles/release/1.47.0.0_2"
    );

    let cfg_xml = r#"
<Configuration Version="1.47.0.0">
  <Items>
    <Item Enabled="True" Name="Hud">
      <Items>
        <Item Enabled="True" Kind="OR" Name="HU_DI_AN_Screaming_sun">
          <Paths>
            <Path>Hud/HU_DI_AN_Screaming_sun/HU_DI_AN_Screaming_sun.mtmod.zip</Path>
          </Paths>
        </Item>
      </Items>
    </Item>
  </Items>
</Configuration>
"#;
    let loc_xml = r#"
<Configuration Version="1.47.0.0">
  <Items>
    <Item Name="HU_DI_AN_Screaming_sun">
      <Localizations>
        <Localization Description="" Language="ru-RU" Name="Screaming Sun" Preview="Hud/Screaming_sun_ru_RU.jpg"/>
      </Localizations>
    </Item>
  </Items>
</Configuration>
"#;

    let catalog = ModCatalog {
        version: "1.47.0.0".to_string(),
        cache_url,
        configuration: quick_xml::de::from_str(cfg_xml).unwrap(),
        localizations: quick_xml::de::from_str(loc_xml).unwrap(),
    };
    let m = catalog.find_mod("HU_DI_AN_Screaming_sun").unwrap();
    assert_eq!(
        catalog.resolve_file_url(m.all_paths()[0]),
        "https://dl-mt-mods-s3.lesta.ru/MOST/MT/ModsFiles/release/1.47.0.0_2/1.47.0.0/Hud/HU_DI_AN_Screaming_sun/HU_DI_AN_Screaming_sun.mtmod.zip"
    );
    assert_eq!(
        catalog.resolve_preview_url(m.preview_path("ru-RU").unwrap()),
        "https://dl-mt-mods-s3.lesta.ru/MOST/MT/ModsFiles/release/1.47.0.0_2/Shared/Hud/Screaming_sun_ru_RU.jpg"
    );
}
