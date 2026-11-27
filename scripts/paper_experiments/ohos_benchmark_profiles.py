#!/usr/bin/env python3
"""OpenHarmony module metadata and benchmark case identifiers for RQ2 evaluation."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class ModuleProfile:
    """Metadata for an evaluated OpenHarmony C++ module."""

    name: str
    rel_root: str
    test_globs: tuple[str, ...]


MODULE_PROFILES: dict[str, ModuleProfile] = {
    'wmserver': ModuleProfile(name='wmserver', rel_root='foundation/window/window_manager/wmserver', test_globs=('test/unittest/**/*.cpp',)),
    'deviceprofile_core': ModuleProfile(name='deviceprofile_core', rel_root='foundation/deviceprofile/device_info_manager/services/core', test_globs=('test/**/*.cpp',)),
    'graphics_effect': ModuleProfile(name='graphics_effect', rel_root='foundation/graphic/graphics_effect', test_globs=('test/unittest/**/*.cpp',)),
    'notification_ans_service': ModuleProfile(name='notification_ans_service', rel_root='base/notification/distributed_notification_service/services/ans', test_globs=('test/unittest/**/*.cpp',)),
    'relational_rdb': ModuleProfile(name='relational_rdb', rel_root='foundation/distributeddatamgr/relational_store', test_globs=('test/native/rdb/**/*.cpp',)),
}

BENCHMARK_CASES_BY_MODULE: dict[str, tuple[str, ...]] = {
    'wmserver': ('WmsUtilsTest.IsFixedOrientation01', 'WmsUtilsTest.IsFixedOrientation02', 'WmsUtilsTest.IsFixedOrientation03', 'WmsUtilsTest.IsFixedOrientation04', 'WmsUtilsTest.IsFixedOrientation05', 'WmsUtilsTest.IsExpectedRotateLandscapeWindow01', 'WmsUtilsTest.IsExpectedRotatableWindow01', 'WmsUtilsTest.IsExpectedRotatableWindow02', 'WmsUtilsTest.IsExpectedRotatableWindow03', 'WmsUtilsTest.IsExpectedRotatableWindow04', 'WmsUtilsTest.IsExpectedRotatableWindow05', 'WmsUtilsTest.IsExpectedRotatableWindow06'),
    'deviceprofile_core': ('ProfileUtilsTest.GetDbKeyAnonyString001', 'ProfileUtilsTest.GetDbKeyAnonyString002', 'ProfileUtilsTest.GetDbKeyAnonyString003', 'ProfileUtilsTest.GetAnonyString001', 'ProfileUtilsTest.GetAnonyString002', 'ProfileUtilsTest.GetAnonyString003', 'ProfileUtilsTest.GenerateDeviceProfileKey001', 'ProfileUtilsTest.GenerateServiceProfileKey001', 'ProfileUtilsTest.GenerateCharProfileKey001', 'ProfileUtilsTest.SplitString001', 'ProfileUtilsTest.SplitString002', 'TrustDeviceProfileTest.GetDeviceId001', 'TrustDeviceProfileTest.GetStatus001', 'ContentSensorManagerTest.Init001', 'ContentSensorManagerTest.UnInit001'),
    'graphics_effect': ('GEVisualEffectTest.SetParam_001', 'GEVisualEffectTest.SetParam_002', 'GEVisualEffectTest.SetParam_003', 'GEVisualEffectTest.SetParam_004', 'GEVisualEffectTest.SetParam_005', 'GEVisualEffectTest.SetParam_006', 'GEVisualEffectTest.SetParam_007', 'GEVisualEffectTest.SetParam_008', 'GEVisualEffectTest.SetParam_009', 'GEVisualEffectContainerTest.AddToChainedFilter_001', 'GEVisualEffectContainerTest.AddToChainedFilter_002', 'GEVisualEffectImplTest.GetFilterType_001', 'GEVisualEffectImplTest.SetParam_001', 'GEVisualEffectImplTest.SetParam_002', 'GEVisualEffectImplTest.SetParam_003', 'GEVisualEffectImplTest.SetParam_005', 'GEVisualEffectImplTest.SetParam_006', 'GEVisualEffectImplTest.SetParam_007', 'GEVisualEffectImplTest.SetParam_008', 'GEVisualEffectImplTest.SetParam_009', 'GEVisualEffectImplTest.SetParam_010', 'GEVisualEffectImplTest.SetParam_011', 'GEVisualEffectImplTest.SetParam_026', 'GEVisualEffectImplTest.SetSoundWaveParams001', 'GEVisualEffectImplTest.SetSoundWaveParam002', 'GEVisualEffectImplTest.SetParam_013', 'GEVisualEffectImplTest.SetParam_014', 'GEVisualEffectImplTest.SetParam_016', 'GEVisualEffectImplTest.SetParamBezierWarpTest_001', 'GEVisualEffectImplTest.SetParamDispersion_001', 'GEVisualEffectImplTest.SetWaterRippleParams_001', 'GEVisualEffectImplTest.SetWaterRippleParams_002', 'GEVisualEffectImplTest.GetMESAParams_001', 'GEVisualEffectImplTest.SetParam_017', 'GEVisualEffectImplTest.SetParam_020', 'GEVisualEffectImplTest.SetParam_022', 'GEVisualEffectImplTest.SetParam_024'),
    'notification_ans_service': ('DistributedDeviceStatusTest.SetDeviceStatus_100', 'DistributedDeviceStatusTest.SetDeviceStatus_200', 'DistributedDeviceStatusTest.SetDeviceStatus_300', 'DistributedDeviceStatusTest.SetDeviceStatus_400'),
    'relational_rdb': ('SqliteUtilsTest.SqliteUtils_Test_001', 'SqliteUtilsTest.SqliteUtils_Test_007', 'SqliteUtilsTest.SqliteUtils_Test_009', 'SqliteUtilsTest.SqliteUtils_Test_0011', 'SqliteUtilsTest.SqliteUtils_Test_0013', 'SqliteUtilsTest.SqliteUtils_Test_0016', 'SqliteUtilsTest.SqliteUtils_Test_0021', 'SqliteUtilsTest.SqliteUtils_Test_0022', 'SqliteUtilsTest.SqliteUtils_Test_0023', 'SqliteUtilsTest.Anonymous_001', 'SqliteUtilsTest.SqlAnonymous_001', 'SqliteUtilsTest.SqlAnonymous_002', 'SqliteUtilsTest.SqlAnonymous_003', 'SqliteUtilsTest.SqliteUtils_Test_0024', 'SqliteUtilsTest.SqliteUtils_Test_0025', 'RdbUtilsTest.RdbStore_SqliteUtils_001', 'RdbUtilsTest.RdbStore_SqliteUtils_004', 'RdbUtilsTest.RdbStore_SqliteUtils_005', 'RdbUtilsTest.RdbStore_SqliteUtils_006', 'RdbUtilsTest.RdbStore_SqliteUtils_007', 'RdbUtilsTest.GetSqlStatementType_001', 'RdbUtilsTest.GetSqlStatementType_002', 'RdbUtilsTest.GetAreaTest', 'ValuesBucketTest.Values_Object_001', 'ValuesBucketTest.Values_Object_002', 'RdbStoreConfigTest.RdbStoreConfig_027', 'RdbStoreConfigTest.RdbStoreConfig_028', 'RdbStoreConfigTest.RdbStoreConfig_030', 'RdbStoreConfigTest.RdbStoreConfig_031', 'RdbStoreConfigTest.RdbStoreConfig_032', 'RdbStoreConfigTest.RdbStoreConfig_039', 'RdbStoreConfigTest.RdbStoreConfig_040'),
}


def supported_cases_for_module(module: str) -> tuple[str, ...]:
    """Return the reference upstream test identifiers for a benchmark module."""
    return BENCHMARK_CASES_BY_MODULE.get(module, ())
