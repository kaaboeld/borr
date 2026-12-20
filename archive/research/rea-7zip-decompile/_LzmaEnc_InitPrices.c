function _LzmaEnc_InitPrices @ 10000ed3c


void _LzmaEnc_InitPrices(long param_1)

{
  int iVar1;
  
  if (*(int *)(param_1 + 0xcc) == 0) {
    _FillDistancesPrices(param_1);
    _FillAlignPrices(param_1);
  }
  iVar1 = *(int *)(param_1 + 0x48) + -1;
  *(int *)(param_1 + 0x7584) = iVar1;
  *(int *)(param_1 + 0x3180) = iVar1;
  *(undefined4 *)(param_1 + 0xec) = 0x40;
  _LenPriceEnc_UpdateTables
            (param_1 + 0x3180,1 << (ulong)(*(uint *)(param_1 + 0xc4) & 0x1f),param_1 + 0x2980,
             param_1 + 0xc30);
  _LenPriceEnc_UpdateTables
            (param_1 + 0x7584,1 << (ulong)(*(uint *)(param_1 + 0xc4) & 0x1f),param_1 + 0x2d80,
             param_1 + 0xc30);
  return;
}

