function _Ppmd7_Update1_0 @ 1000156fc


void _Ppmd7_Update1_0(long *param_1)

{
  int iVar1;
  byte bVar2;
  ushort uVar3;
  bool bVar4;
  long lVar5;
  
  lVar5 = param_1[2];
  bVar2 = *(byte *)(lVar5 + 1);
  uVar3 = *(ushort *)(*param_1 + 2);
  bVar4 = uVar3 < (ushort)((ushort)bVar2 << 1);
  *(uint *)(param_1 + 4) = (uint)bVar4;
  iVar1 = *(int *)((long)param_1 + 0x2c);
  if (bVar4) {
    iVar1 = iVar1 + 1;
  }
  *(int *)((long)param_1 + 0x2c) = iVar1;
  *(ushort *)(*param_1 + 2) = uVar3 + 4;
  *(byte *)(lVar5 + 1) = bVar2 + 4;
  if (0x78 < bVar2) {
    _Ppmd7_Rescale(param_1);
  }
  _Ppmd7_NextContext(param_1);
  return;
}

