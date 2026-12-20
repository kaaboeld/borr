function _Ppmd7_CreateSuccessors @ 100015098


void _Ppmd7_CreateSuccessors(undefined8 *param_1)

{
  uint uVar1;
  uint uVar2;
  char cVar3;
  int iVar4;
  int iVar5;
  char cVar6;
  long lVar7;
  char *pcVar8;
  char *pcVar9;
  uint uVar10;
  uint uVar11;
  ushort *puVar12;
  ushort *puVar13;
  char cVar14;
  char **ppcVar15;
  char *local_268 [64];
  long local_68;
  
  local_68 = *(long *)PTR____stack_chk_guard_100180c30;
  puVar13 = (ushort *)*param_1;
  pcVar8 = (char *)param_1[2];
  uVar2 = *(uint *)(pcVar8 + 2);
  if (*(int *)(param_1 + 3) != 0) {
    local_268[0] = pcVar8;
  }
  uVar10 = (uint)(*(int *)(param_1 + 3) != 0);
  uVar1 = *(uint *)(puVar13 + 4);
  lVar7 = param_1[8];
  if (uVar1 != 0) {
    uVar11 = uVar10;
    do {
      puVar13 = (ushort *)(lVar7 + (ulong)uVar1);
      if (*puVar13 == 1) {
        puVar12 = puVar13 + 1;
      }
      else {
        puVar12 = (ushort *)(lVar7 + -6 + (ulong)*(uint *)(puVar13 + 2));
        do {
          puVar12 = puVar12 + 3;
        } while ((char)*puVar12 != *pcVar8);
      }
      if (*(uint *)(puVar12 + 1) != uVar2) {
        puVar13 = (ushort *)(lVar7 + (ulong)*(uint *)(puVar12 + 1));
        uVar10 = uVar11;
        if (uVar11 == 0) goto LAB_10001526c;
        break;
      }
      uVar10 = uVar11 + 1;
      local_268[uVar11] = (char *)puVar12;
      uVar1 = *(uint *)(puVar13 + 4);
      uVar11 = uVar10;
    } while (uVar1 != 0);
  }
  cVar3 = *(char *)(lVar7 + (ulong)uVar2);
  if (*puVar13 == 1) {
    cVar14 = *(char *)((long)puVar13 + 3);
  }
  else {
    pcVar8 = (char *)(lVar7 + (ulong)*(uint *)(puVar13 + 2));
    do {
      pcVar9 = pcVar8;
      pcVar8 = pcVar9 + 6;
    } while (*pcVar9 != cVar3);
    iVar4 = (byte)pcVar9[1] - 1;
    iVar5 = ((uint)puVar13[1] - (uint)*puVar13) - (uint)(byte)pcVar9[1];
    uVar1 = iVar5 + 1;
    uVar11 = iVar4 * 2;
    cVar6 = '\0';
    if (uVar1 * 2 != 0) {
      cVar6 = (char)((uVar11 + iVar5) / (uVar1 * 2));
    }
    cVar14 = uVar1 < (uint)(iVar4 * 5);
    if (uVar1 < uVar11) {
      cVar14 = cVar6 + '\x01';
    }
    cVar14 = cVar14 + '\x01';
  }
  puVar12 = puVar13;
  ppcVar15 = local_268 + (uVar10 - 1);
  do {
    if (param_1[10] == param_1[9]) {
      if (*(uint *)(param_1 + 0x26) == 0) {
        puVar13 = (ushort *)_Ppmd7_AllocUnitsRare(param_1,0);
        if (puVar13 == (ushort *)0x0) break;
        lVar7 = param_1[8];
      }
      else {
        puVar13 = (ushort *)(lVar7 + (ulong)*(uint *)(param_1 + 0x26));
        *(undefined4 *)(param_1 + 0x26) = *(undefined4 *)puVar13;
      }
    }
    else {
      puVar13 = (ushort *)(param_1[10] + -0xc);
      param_1[10] = puVar13;
    }
    *puVar13 = 1;
    *(char *)(puVar13 + 1) = cVar3;
    *(char *)((long)puVar13 + 3) = cVar14;
    *(uint *)(puVar13 + 2) = uVar2 + 1;
    *(int *)(puVar13 + 4) = (int)puVar12 - (int)lVar7;
    *(int *)(*ppcVar15 + 2) = (int)puVar13 - (int)lVar7;
    uVar10 = uVar10 - 1;
    puVar12 = puVar13;
    ppcVar15 = ppcVar15 + -1;
  } while (uVar10 != 0);
LAB_10001526c:
  if (*(long *)PTR____stack_chk_guard_100180c30 != local_68) {
                    /* WARNING: Subroutine does not return */
    ___stack_chk_fail(puVar13);
  }
  return;
}

