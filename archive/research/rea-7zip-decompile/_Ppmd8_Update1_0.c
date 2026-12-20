function _Ppmd8_Update1_0 @ 10001826c


void _Ppmd8_Update1_0(long *param_1)

{
  int iVar1;
  byte bVar2;
  ushort uVar3;
  long lVar4;
  
  lVar4 = param_1[2];
  bVar2 = *(byte *)(lVar4 + 1);
  uVar3 = *(ushort *)(*param_1 + 2);
  *(uint *)(param_1 + 4) = (uint)(uVar3 <= (ushort)((ushort)bVar2 * 2));
  iVar1 = *(int *)((long)param_1 + 0x2c);
  if (uVar3 <= (ushort)((ushort)bVar2 * 2)) {
    iVar1 = iVar1 + 1;
  }
  *(int *)((long)param_1 + 0x2c) = iVar1;
  *(ushort *)(*param_1 + 2) = uVar3 + 4;
  *(byte *)(lVar4 + 1) = bVar2 + 4;
  if (0x78 < bVar2) {
    _Ppmd8_Rescale(param_1);
  }
  _Ppmd8_NextContext(param_1);
  return;
}

