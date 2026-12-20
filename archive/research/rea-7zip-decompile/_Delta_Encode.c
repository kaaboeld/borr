function _Delta_Encode @ 100007914


void _Delta_Encode(void *param_1,uint param_2,long param_3,ulong param_4)

{
  uint uVar1;
  long lVar2;
  char *pcVar3;
  char *pcVar4;
  char cVar5;
  long lVar6;
  ulong uVar7;
  ulong uVar8;
  char acStack_159 [257];
  long local_58;
  
  local_58 = *(long *)PTR____stack_chk_guard_100180c30;
  if (param_4 != 0) {
    uVar8 = (ulong)param_2;
    _memcpy(acStack_159 + 1,param_1,(ulong)(param_2 - 1) + 1);
    if (param_2 < param_4) {
      lVar6 = 0;
      lVar2 = (param_3 + param_4) - uVar8;
      do {
        cVar5 = *(char *)(lVar2 + lVar6);
        *(char *)((long)param_1 + lVar6) = cVar5;
        lVar6 = lVar6 + 1;
      } while (param_2 != (uint)lVar6);
      pcVar4 = (char *)(lVar2 + lVar6);
      if (((int)param_4 - param_2 & 1) == 0) goto LAB_100007a40;
      pcVar3 = pcVar4 + -1;
      cVar5 = cVar5 - *(char *)(param_3 + param_4 + (uVar8 << 1 ^ 0xffffffffffffffff) + lVar6);
      while( true ) {
        *pcVar3 = cVar5;
        pcVar4 = pcVar3;
LAB_100007a40:
        if (pcVar4 == (char *)(param_3 + uVar8)) break;
        pcVar4[-1] = pcVar4[-1] - pcVar4[-1 - uVar8];
        pcVar3 = pcVar4 + -2;
        cVar5 = *pcVar3 - pcVar4[-2 - uVar8];
      }
      do {
        uVar7 = uVar8 - 1;
        *(char *)(param_3 + -1 + uVar8) = *(char *)(param_3 + -1 + uVar8) - acStack_159[uVar8];
        uVar8 = uVar7;
      } while (uVar7 != 0);
    }
    else {
      uVar8 = 0;
      do {
        cVar5 = *(char *)(param_3 + uVar8);
        *(char *)(param_3 + uVar8) = cVar5 - acStack_159[(uVar8 & 0xffffffff) + 1];
        acStack_159[(uVar8 & 0xffffffff) + 1] = cVar5;
        uVar8 = uVar8 + 1;
      } while (param_4 != (uVar8 & 0xffffffff));
      lVar6 = 0;
      do {
        uVar1 = 0;
        if ((uint)uVar8 != param_2) {
          uVar1 = (uint)uVar8;
        }
        uVar8 = (ulong)(uVar1 + 1);
        *(char *)((long)param_1 + lVar6) = acStack_159[(ulong)uVar1 + 1];
        lVar6 = lVar6 + 1;
      } while (param_2 != (uint)lVar6);
    }
  }
  if (*(long *)PTR____stack_chk_guard_100180c30 != local_58) {
                    /* WARNING: Subroutine does not return */
    ___stack_chk_fail();
  }
  return;
}

