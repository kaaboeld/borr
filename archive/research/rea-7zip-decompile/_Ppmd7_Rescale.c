function _Ppmd7_Rescale @ 100015434


void _Ppmd7_Rescale(long *param_1)

{
  char *pcVar1;
  undefined4 *puVar2;
  undefined4 uVar3;
  uint uVar4;
  byte bVar5;
  undefined2 uVar6;
  ushort uVar7;
  byte bVar8;
  int iVar9;
  undefined4 *puVar10;
  bool bVar11;
  undefined4 *puVar12;
  long lVar13;
  uint uVar14;
  uint uVar15;
  int iVar16;
  ushort *puVar17;
  ulong uVar18;
  undefined4 *puVar19;
  undefined4 *puVar20;
  uint uVar21;
  
  puVar17 = (ushort *)*param_1;
  puVar12 = (undefined4 *)param_1[2];
  puVar2 = (undefined4 *)(param_1[8] + (ulong)*(uint *)(puVar17 + 2));
  if (puVar12 != puVar2) {
    uVar3 = *puVar12;
    uVar6 = *(undefined2 *)(puVar12 + 1);
    do {
      puVar19 = puVar12;
      puVar12 = (undefined4 *)((long)puVar19 + -6);
      *puVar19 = *puVar12;
      *(undefined2 *)(puVar19 + 1) = *(undefined2 *)((long)puVar19 + -2);
    } while (puVar12 != puVar2);
    *puVar12 = uVar3;
    *(undefined2 *)((long)puVar19 + -2) = uVar6;
    puVar17 = (ushort *)*param_1;
  }
  uVar14 = (uint)*(byte *)((long)puVar12 + 1);
  uVar21 = puVar17[1] - uVar14;
  bVar11 = (int)param_1[3] != 0;
  if (bVar11) {
    uVar14 = *(byte *)((long)puVar12 + 1) + 1;
  }
  uVar14 = uVar14 + 4 >> 1;
  iVar16 = *puVar17 - 1;
  *(char *)((long)puVar12 + 1) = (char)uVar14;
  do {
    puVar19 = puVar12;
    puVar12 = (undefined4 *)((long)puVar19 + 6);
    bVar5 = *(byte *)((long)puVar19 + 7);
    uVar15 = (uint)bVar5 + (uint)bVar11;
    *(char *)((long)puVar19 + 7) = (char)(uVar15 >> 1);
    if ((uint)*(byte *)((long)puVar19 + 1) < uVar15 >> 1) {
      uVar3 = *puVar12;
      uVar6 = *(undefined2 *)((long)puVar19 + 10);
      puVar10 = puVar19;
      do {
        puVar20 = puVar10;
        *(undefined4 *)((long)puVar20 + 6) = *puVar20;
        *(undefined2 *)((long)puVar20 + 10) = *(undefined2 *)(puVar20 + 1);
        if (puVar20 == puVar2) break;
        puVar10 = (undefined4 *)((long)puVar20 + -6);
      } while ((uint)*(byte *)((long)puVar20 + -5) < uVar15 >> 1);
      *(undefined2 *)(puVar20 + 1) = uVar6;
      *puVar20 = uVar3;
    }
    uVar21 = uVar21 - bVar5;
    uVar14 = uVar14 + (uVar15 >> 1);
    iVar16 = iVar16 + -1;
    if (iVar16 == 0) {
      if (*(char *)((long)puVar19 + 7) == '\0') {
        lVar13 = -5;
        iVar16 = 0;
        do {
          iVar16 = iVar16 + 1;
          pcVar1 = (char *)((long)puVar12 + lVar13);
          lVar13 = lVar13 + -6;
        } while (*pcVar1 == '\0');
        uVar21 = uVar21 + iVar16;
        puVar17 = (ushort *)*param_1;
        uVar7 = *puVar17;
        iVar9 = (uint)uVar7 - iVar16;
        *puVar17 = (ushort)iVar9;
        uVar18 = (ulong)uVar7 + 1 >> 1;
        if (uVar7 - 1 == iVar16) {
          uVar14 = (uint)*(byte *)((long)puVar2 + 1);
          do {
            uVar14 = uVar14 + 1 >> 1;
            bVar11 = 3 < uVar21;
            uVar21 = uVar21 >> 1;
          } while (bVar11);
          uVar7 = *(ushort *)(puVar2 + 1);
          *(undefined4 *)(puVar17 + 1) = *puVar2;
          puVar17[3] = uVar7;
          *(char *)((long)puVar17 + 3) = (char)uVar14;
          param_1[2] = (long)(puVar17 + 1);
          bVar5 = *(byte *)((long)param_1 + uVar18 + 0xaf);
          *puVar2 = *(undefined4 *)((long)param_1 + (ulong)bVar5 * 4 + 0x130);
          *(int *)((long)param_1 + (ulong)bVar5 * 4 + 0x130) = (int)puVar2 - (int)param_1[8];
          return;
        }
        uVar15 = iVar9 + 1;
        if ((uint)uVar18 != uVar15 >> 1) {
          uVar15 = uVar15 >> 1;
          bVar5 = *(byte *)((long)param_1 + uVar18 + 0xaf);
          bVar8 = *(byte *)((long)param_1 + (ulong)uVar15 + 0xaf);
          if ((uint)bVar5 != (uint)bVar8) {
            uVar4 = *(uint *)((long)param_1 + (ulong)(uint)bVar8 * 4 + 0x130);
            if (uVar4 == 0) {
              _Ppmd7_SplitBlock(param_1);
            }
            else {
              puVar19 = (undefined4 *)(param_1[8] + (ulong)uVar4);
              *(undefined4 *)((long)param_1 + (ulong)bVar8 * 4 + 0x130) = *puVar19;
              *(uint *)(puVar17 + 2) = uVar4;
              puVar12 = puVar2;
              do {
                *puVar19 = *puVar12;
                puVar19[1] = puVar12[1];
                puVar19[2] = puVar12[2];
                puVar12 = puVar12 + 3;
                puVar19 = puVar19 + 3;
                uVar15 = uVar15 - 1;
              } while (uVar15 != 0);
              *puVar2 = *(undefined4 *)((long)param_1 + (ulong)(uint)bVar5 * 4 + 0x130);
              *(int *)((long)param_1 + (ulong)bVar5 * 4 + 0x130) = (int)puVar2 - (int)param_1[8];
            }
          }
        }
      }
      lVar13 = *param_1;
      *(short *)(lVar13 + 2) = ((short)uVar21 + (short)uVar14) - (short)(uVar21 >> 1);
      param_1[2] = param_1[8] + (ulong)*(uint *)(lVar13 + 4);
      return;
    }
  } while( true );
}

