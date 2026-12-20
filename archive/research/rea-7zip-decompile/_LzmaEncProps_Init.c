function _LzmaEncProps_Init @ 10000df3c


/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void _LzmaEncProps_Init(undefined8 *param_1)

{
  undefined8 uVar1;
  undefined8 uVar2;
  
  *param_1 = DAT_1001448e0;
  uVar2 = _UNK_100144908;
  uVar1 = _DAT_100144900;
  *(undefined4 *)((long)param_1 + 0x34) = 0xffffffff;
  param_1[1] = 0xffffffffffffffff;
  param_1[2] = 0xffffffffffffffff;
  param_1[3] = 0xffffffffffffffff;
  *(undefined4 *)(param_1 + 4) = 0xffffffff;
  *(undefined8 *)((long)param_1 + 0x2c) = uVar2;
  *(undefined8 *)((long)param_1 + 0x24) = uVar1;
  param_1[8] = 0;
  param_1[9] = 0;
  param_1[7] = 0xffffffffffffffff;
  return;
}

