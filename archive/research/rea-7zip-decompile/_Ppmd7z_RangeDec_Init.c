function _Ppmd7z_RangeDec_Init @ 100015a94


bool _Ppmd7z_RangeDec_Init(undefined8 *param_1)

{
  bool bVar1;
  int iVar2;
  uint uVar3;
  uint uVar4;
  
  *param_1 = 0xffffffff;
  iVar2 = (**(code **)param_1[2])();
  if (iVar2 == 0) {
    uVar4 = *(uint *)((long)param_1 + 4);
    iVar2 = 4;
    do {
      uVar3 = (**(code **)param_1[2])();
      uVar4 = uVar3 | uVar4 << 8;
      *(uint *)((long)param_1 + 4) = uVar4;
      iVar2 = iVar2 + -1;
    } while (iVar2 != 0);
    bVar1 = uVar4 != 0xffffffff;
  }
  else {
    bVar1 = false;
  }
  return bVar1;
}

