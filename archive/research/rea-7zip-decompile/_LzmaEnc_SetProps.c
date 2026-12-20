function _LzmaEnc_SetProps @ 10000e454


undefined8 _LzmaEnc_SetProps(long param_1,undefined8 *param_2)

{
  undefined8 uVar1;
  int iVar2;
  uint uVar3;
  int iVar4;
  undefined8 local_70;
  undefined8 uStack_68;
  undefined8 local_60;
  undefined8 uStack_58;
  undefined8 local_50;
  undefined8 uStack_48;
  undefined8 local_40;
  undefined8 uStack_38;
  undefined8 local_30;
  undefined8 uStack_28;
  
  uStack_48 = param_2[5];
  local_50 = param_2[4];
  uStack_38 = param_2[7];
  local_40 = param_2[6];
  uStack_28 = param_2[9];
  local_30 = param_2[8];
  uStack_68 = param_2[1];
  local_70 = *param_2;
  uStack_58 = param_2[3];
  local_60 = param_2[2];
  _LzmaEncProps_Normalize(&local_70);
  uVar1 = 5;
  if ((((int)uStack_68 < 9) && (uStack_68._4_4_ < 5)) && ((int)local_60 < 5)) {
    uVar1 = 0;
    if (0xefffffff < local_70._4_4_) {
      local_70._4_4_ = 0xf0000000;
    }
    *(uint *)(param_1 + 0xf4) = local_70._4_4_;
    uVar3 = (uint)uStack_58;
    if ((uint)uStack_58 < 6) {
      uVar3 = 5;
    }
    if (0x110 < uVar3) {
      uVar3 = 0x111;
    }
    *(uint *)(param_1 + 0x48) = uVar3;
    *(int *)(param_1 + 0xbc) = (int)uStack_68;
    *(int *)(param_1 + 0xc0) = uStack_68._4_4_;
    *(int *)(param_1 + 0xc4) = (int)local_60;
    iVar2 = (int)local_50;
    if ((int)local_50 < 3) {
      iVar2 = 2;
    }
    if (3 < iVar2) {
      iVar2 = 4;
    }
    iVar4 = 4;
    if (uStack_58._4_4_ != 0) {
      iVar4 = iVar2;
    }
    *(bool *)(param_1 + 0x749) = uStack_58._4_4_ != 0;
    if (4 < (int)local_50) {
      iVar4 = 5;
    }
    *(int *)(param_1 + 0x784) = iVar4;
    *(char *)(param_1 + 0x799) = (char)((ulong)local_50 >> 0x20);
    *(undefined4 *)(param_1 + 0x764) = (undefined4)uStack_48;
    *(uint *)(param_1 + 0xcc) = (uint)(local_60._4_4_ == 0);
    *(undefined4 *)(param_1 + 0xd0) = uStack_48._4_4_;
    *(uint *)(param_1 + 0xd8) = (uint)(1 < (int)local_40);
    *(undefined8 *)(param_1 + 0x4a8) = local_30;
    *(undefined4 *)(param_1 + 0x49c) = local_40._4_4_;
    *(undefined4 *)(param_1 + 0x154) = local_40._4_4_;
    *(undefined8 *)(param_1 + 0x4a0) = uStack_28;
    *(undefined8 *)(param_1 + 0x158) = uStack_28;
    *(undefined8 *)(param_1 + 0x160) = local_30;
  }
  return uVar1;
}

