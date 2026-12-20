function _Ppmd7z_RangeEnc_ShiftLow @ 10001687c


void _Ppmd7z_RangeEnc_ShiftLow(long param_1)

{
  char cVar1;
  ulong uVar2;
  long lVar3;
  
  uVar2 = *(ulong *)(param_1 + 0x70);
  if (uVar2 >> 0x18 == 0xff) {
    lVar3 = *(long *)(param_1 + 0x78) + 1;
  }
  else {
    cVar1 = *(char *)(param_1 + 0x6c);
    do {
      (*(code *)**(undefined8 **)(param_1 + 0x80))
                (*(undefined8 **)(param_1 + 0x80),cVar1 + *(char *)(param_1 + 0x74));
      cVar1 = -1;
      lVar3 = *(long *)(param_1 + 0x78) + -1;
      *(long *)(param_1 + 0x78) = lVar3;
    } while (lVar3 != 0);
    uVar2 = *(ulong *)(param_1 + 0x70);
    *(char *)(param_1 + 0x6c) = (char)(uVar2 >> 0x18);
    lVar3 = 1;
  }
  *(ulong *)(param_1 + 0x70) = (ulong)(uint)((int)uVar2 << 8);
  *(long *)(param_1 + 0x78) = lVar3;
  return;
}

