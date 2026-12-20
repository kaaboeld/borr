function _Ppmd7_Update2 @ 100015764


void _Ppmd7_Update2(long *param_1)

{
  byte bVar1;
  long lVar2;
  
  lVar2 = param_1[2];
  bVar1 = *(byte *)(lVar2 + 1);
  *(int *)((long)param_1 + 0x2c) = (int)param_1[6];
  *(short *)(*param_1 + 2) = *(short *)(*param_1 + 2) + 4;
  *(byte *)(lVar2 + 1) = bVar1 + 4;
  if (0x78 < bVar1) {
    _Ppmd7_Rescale(param_1);
  }
  _Ppmd7_UpdateModel(param_1);
  return;
}

