// Getting enemy locations:
// - Find enemy gimmicks in SYS_GimmickLocation
// - Get map name from SYS_MapList
// - Get location name from maXXa_GMK_Location
// - Get enemies from maXXa_GMK_EnemyPop

// 6C50B44E 	 -> GMK_Location -> LocationName
// or 6C50B44E 	 -> SYS_GimmickLocation#GimmickID -> 6C50B44E 	 -> GMK_Location ...
// 4CECED20 instead of SYS_GimmickLocation for DLC

// ma25a_XX_GMK_EnemyPop iterate XX to list challenge battle enemies

// Map minimap:
// Scale 1 (bdat scale_max) then relative coords

mod images;
