function _Ppmd7_Update1 @ 1000153a8


void _Ppmd7_Update1(long *param_1)

{
  uint uVar1;
  undefined4 uVar2;
  byte bVar3;
  undefined2 uVar4;
  undefined4 *puVar5;
  undefined4 *puVar6;
  
  puVar5 = (undefined4 *)param_1[2];
  bVar3 = *(byte *)((long)puVar5 + 1);
  uVar1 = bVar3 + 4;
  *(short *)(*param_1 + 2) = *(short *)(*param_1 + 2) + 4;
  *(char *)((long)puVar5 + 1) = (char)uVar1;
  if (*(byte *)((long)puVar5 + -5) < uVar1) {
    uVar4 = *(undefined2 *)(puVar5 + 1);
    uVar2 = *puVar5;
    puVar6 = (undefined4 *)((long)puVar5 + -6);
    *puVar5 = *puVar6;
    *(undefined2 *)(puVar5 + 1) = *(undefined2 *)((long)puVar5 + -2);
    *puVar6 = uVar2;
    *(undefined2 *)((long)puVar5 + -2) = uVar4;
    param_1[2] = (long)puVar6;
    if (0x78 < bVar3) {
      _Ppmd7_Rescale(param_1);
    }
  }
  _Ppmd7_NextContext(param_1);
  return;
}

