function _LenEnc_Encode @ 100012040


void _LenEnc_Encode(ushort *param_1,uint *param_2,ulong param_3,int param_4)

{
  ushort uVar1;
  uint uVar2;
  uint uVar3;
  uint uVar4;
  long lVar5;
  uint uVar6;
  ushort *puVar7;
  uint uVar8;
  uint uVar9;
  uint uVar10;
  
  uVar1 = *param_1;
  uVar9 = (*param_2 >> 0xb) * (uint)uVar1;
  uVar8 = (uint)param_3;
  puVar7 = param_1;
  if (7 < uVar8) {
    uVar10 = *param_2 - uVar9;
    *(ulong *)(param_2 + 2) = *(long *)(param_2 + 2) + (ulong)uVar9;
    *param_1 = uVar1 - (uVar1 >> 5);
    if (uVar10 >> 0x18 == 0) {
      uVar10 = uVar10 * 0x100;
      _RangeEnc_ShiftLow(param_2);
    }
    puVar7 = param_1 + 8;
    uVar1 = *puVar7;
    uVar9 = (uVar10 >> 0xb) * (uint)uVar1;
    if (0xf < uVar8) {
      uVar10 = uVar10 - uVar9;
      *(ulong *)(param_2 + 2) = *(long *)(param_2 + 2) + (ulong)uVar9;
      *puVar7 = uVar1 - (uVar1 >> 5);
      if (uVar10 >> 0x18 == 0) {
        uVar10 = uVar10 * 0x100;
        _RangeEnc_ShiftLow(param_2);
      }
      *param_2 = uVar10;
      _LitEnc_Encode(param_2,param_1 + 0x100,uVar8 - 0x10);
      return;
    }
    param_3 = (ulong)(uVar8 - 8);
  }
  *puVar7 = uVar1 + (short)(0x800 - uVar1 >> 5);
  if (uVar9 >> 0x18 == 0) {
    uVar9 = uVar9 << 8;
    _RangeEnc_ShiftLow(param_2);
  }
  uVar2 = param_4 << 4;
  uVar8 = (uint)(param_3 >> 2) & 0x3fffffff;
  uVar1 = puVar7[(ulong)uVar2 + 1];
  uVar3 = (uVar9 >> 0xb) * (uint)uVar1;
  uVar6 = (uint)param_3;
  uVar10 = uVar3 & -(uVar6 >> 2);
  lVar5 = *(long *)(param_2 + 2) + (ulong)uVar10;
  *(long *)(param_2 + 2) = lVar5;
  uVar4 = uVar8 - 1;
  uVar9 = ((uVar9 & -(uVar6 >> 2)) - uVar10) + (uVar3 & uVar4);
  puVar7[(ulong)uVar2 + 1] = uVar1 + (short)(((uVar4 & 0x7e1) - (uint)uVar1) + 0x1f >> 5);
  if (uVar9 >> 0x18 == 0) {
    uVar9 = uVar9 * 0x100;
    _RangeEnc_ShiftLow(param_2);
    lVar5 = *(long *)(param_2 + 2);
  }
  uVar8 = uVar8 + 2;
  uVar4 = uVar6 >> 1 & 1;
  uVar1 = puVar7[(ulong)uVar2 + (ulong)uVar8];
  uVar3 = (uVar9 >> 0xb) * (uint)uVar1;
  uVar10 = uVar3 & -uVar4;
  lVar5 = lVar5 + (ulong)uVar10;
  *(long *)(param_2 + 2) = lVar5;
  uVar9 = ((uVar9 & -uVar4) - uVar10) + (uVar3 & uVar4 - 1);
  puVar7[(ulong)uVar2 + (ulong)uVar8] =
       uVar1 + (short)(((uVar4 - 1 & 0x7e1) - (uint)uVar1) + 0x1f >> 5);
  if (uVar9 >> 0x18 == 0) {
    uVar9 = uVar9 * 0x100;
    _RangeEnc_ShiftLow(param_2);
    lVar5 = *(long *)(param_2 + 2);
  }
  uVar4 = uVar4 | uVar8 * 2;
  uVar1 = puVar7[(ulong)uVar2 + (ulong)uVar4];
  uVar10 = (uVar9 >> 0xb) * (uint)uVar1;
  uVar3 = -(uVar6 & 1);
  uVar8 = uVar10 & uVar3;
  *(ulong *)(param_2 + 2) = lVar5 + (ulong)uVar8;
  uVar6 = (uVar6 & 1) - 1;
  uVar9 = ((uVar9 & uVar3) - uVar8) + (uVar10 & uVar6);
  puVar7[(ulong)uVar2 + (ulong)uVar4] = uVar1 + (short)(((uVar6 & 0x7e1) - (uint)uVar1) + 0x1f >> 5)
  ;
  if (uVar9 >> 0x18 == 0) {
    uVar9 = uVar9 * 0x100;
    _RangeEnc_ShiftLow(param_2);
  }
  *param_2 = uVar9;
  return;
}

