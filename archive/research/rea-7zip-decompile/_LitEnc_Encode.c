function _LitEnc_Encode @ 100011edc


void _LitEnc_Encode(uint *param_1,long param_2,uint param_3)

{
  uint uVar1;
  ushort uVar2;
  uint uVar3;
  uint uVar4;
  uint uVar5;
  uint uVar6;
  
  uVar6 = *param_1;
  param_3 = param_3 | 0x100;
  do {
    uVar5 = param_3 >> 7 & 1;
    uVar2 = *(ushort *)(param_2 + (ulong)(param_3 >> 8) * 2);
    uVar3 = (uVar6 >> 0xb) * (uint)uVar2;
    uVar4 = -uVar5;
    uVar1 = uVar3 & uVar4;
    *(ulong *)(param_1 + 2) = *(long *)(param_1 + 2) + (ulong)uVar1;
    uVar5 = uVar5 - 1;
    uVar6 = ((uVar6 & uVar4) - uVar1) + (uVar3 & uVar5);
    *(ushort *)(param_2 + (ulong)(param_3 >> 8) * 2) =
         uVar2 + (short)(((uVar5 & 0x7e1) - (uint)uVar2) + 0x1f >> 5);
    if (uVar6 >> 0x18 == 0) {
      uVar6 = uVar6 * 0x100;
      _RangeEnc_ShiftLow(param_1);
    }
    param_3 = param_3 << 1;
  } while (param_3 < 0x10000);
  *param_1 = uVar6;
  return;
}

