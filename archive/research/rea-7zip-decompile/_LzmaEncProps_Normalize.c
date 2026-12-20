function _LzmaEncProps_Normalize @ 10000df78


void _LzmaEncProps_Normalize(uint *param_1)

{
  uint uVar1;
  uint uVar2;
  uint uVar3;
  uint uVar4;
  
  uVar3 = param_1[1];
  uVar1 = 5;
  if (-1 < (int)*param_1) {
    uVar1 = *param_1;
  }
  *param_1 = uVar1;
  if (uVar3 == 0) {
    uVar3 = 1 << (ulong)(uVar1 + 0x14 & 0x1f);
    if (8 < uVar1) {
      uVar3 = 0x10000000;
    }
    if (uVar1 < 5) {
      uVar3 = 0x10000 << (ulong)((uVar1 & 0xf) << 1);
    }
    param_1[1] = uVar3;
  }
  if (*(ulong *)(param_1 + 0xe) < (ulong)uVar3) {
    uVar2 = (uint)*(ulong *)(param_1 + 0xe);
    if (uVar2 < 0x1001) {
      uVar2 = 0x1000;
    }
    if (uVar2 < uVar3) {
      param_1[1] = uVar2;
    }
  }
  if ((int)param_1[2] < 0) {
    param_1[2] = 3;
  }
  if ((int)param_1[3] < 0) {
    param_1[3] = 0;
  }
  if ((int)param_1[4] < 0) {
    param_1[4] = 2;
  }
  uVar3 = param_1[5];
  if ((int)uVar3 < 0) {
    uVar3 = (uint)(4 < uVar1);
    param_1[5] = uVar3;
  }
  uVar2 = param_1[6];
  if ((int)uVar2 < 0) {
    uVar2 = 0x20;
    if (6 < uVar1) {
      uVar2 = 0x40;
    }
    param_1[6] = uVar2;
  }
  uVar1 = param_1[7];
  if ((int)uVar1 < 0) {
    uVar1 = (uint)(uVar3 != 0);
    param_1[7] = uVar1;
  }
  if ((int)param_1[8] < 0) {
    uVar4 = 4;
    if (uVar1 == 0) {
      uVar4 = 5;
    }
    param_1[8] = uVar4;
  }
  if (param_1[10] == 0) {
    param_1[10] = (uVar2 >> 1) + 0x10 >> (uVar1 == 0);
  }
  if (-1 < (int)param_1[0xc]) {
    return;
  }
  uVar2 = 1;
  if (uVar3 != 0 && uVar1 != 0) {
    uVar2 = 2;
  }
  param_1[0xc] = uVar2;
  return;
}

