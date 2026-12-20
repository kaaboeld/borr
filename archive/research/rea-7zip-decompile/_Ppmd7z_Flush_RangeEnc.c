function _Ppmd7z_Flush_RangeEnc @ 10001684c


void _Ppmd7z_Flush_RangeEnc(undefined8 param_1)

{
  int iVar1;
  
  iVar1 = 5;
  do {
    _Ppmd7z_RangeEnc_ShiftLow(param_1);
    iVar1 = iVar1 + -1;
  } while (iVar1 != 0);
  return;
}

