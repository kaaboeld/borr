function _RangeEnc_ShiftLow @ 100011f8c


void _RangeEnc_ShiftLow(long param_1)

{
  long lVar1;
  char cVar2;
  ulong uVar3;
  char *pcVar4;
  
  uVar3 = *(ulong *)(param_1 + 8);
  *(ulong *)(param_1 + 8) = (ulong)((uint)uVar3 << 8);
  if (uVar3 >> 0x18 == 0xff) {
    *(long *)(param_1 + 0x10) = *(long *)(param_1 + 0x10) + 1;
  }
  else {
    cVar2 = (char)(uVar3 >> 0x20);
    pcVar4 = *(char **)(param_1 + 0x18) + 1;
    **(char **)(param_1 + 0x18) = (char)*(undefined4 *)(param_1 + 4) + cVar2;
    *(uint *)(param_1 + 4) = (uint)uVar3 >> 0x18;
    *(char **)(param_1 + 0x18) = pcVar4;
    if (pcVar4 == *(char **)(param_1 + 0x20)) {
      _RangeEnc_FlushStream(param_1);
    }
    if (*(long *)(param_1 + 0x10) != 0) {
      do {
        pcVar4 = *(char **)(param_1 + 0x18) + 1;
        **(char **)(param_1 + 0x18) = cVar2 + -1;
        *(char **)(param_1 + 0x18) = pcVar4;
        if (pcVar4 == *(char **)(param_1 + 0x20)) {
          _RangeEnc_FlushStream(param_1);
        }
        lVar1 = *(long *)(param_1 + 0x10) + -1;
        *(long *)(param_1 + 0x10) = lVar1;
      } while (lVar1 != 0);
    }
  }
  return;
}

