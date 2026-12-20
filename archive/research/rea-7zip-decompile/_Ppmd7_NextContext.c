function _Ppmd7_NextContext @ 1000156c4


void _Ppmd7_NextContext(ulong *param_1)

{
  ulong uVar1;
  
  if (((int)param_1[3] == 0) &&
     (uVar1 = param_1[8] + (ulong)*(ushort *)(param_1[2] + 4) * 0x10000 +
              (ulong)*(ushort *)(param_1[2] + 2), param_1[0xb] < uVar1)) {
    *param_1 = uVar1;
    param_1[1] = uVar1;
    return;
  }
  _Ppmd7_UpdateModel();
  return;
}

