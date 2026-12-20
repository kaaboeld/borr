function _Ppmd7_UpdateModel @ 100014c98


void _Ppmd7_UpdateModel(long *param_1)

{
  short *psVar1;
  byte *pbVar2;
  undefined4 *puVar3;
  undefined4 uVar4;
  char cVar5;
  byte bVar6;
  byte bVar7;
  undefined2 uVar8;
  ushort uVar9;
  ushort uVar10;
  ushort uVar11;
  uint uVar12;
  long lVar13;
  undefined4 *puVar14;
  byte bVar15;
  uint uVar16;
  long lVar17;
  uint uVar18;
  int iVar19;
  char *pcVar21;
  char *pcVar20;
  undefined1 *puVar22;
  ulong uVar23;
  undefined4 *puVar24;
  short sVar25;
  uint uVar26;
  ushort *puVar27;
  ushort *puVar28;
  uint uVar29;
  short sVar30;
  
  if (((byte)((char *)param_1[2])[1] < 0x1f) && (*(uint *)(*param_1 + 8) != 0)) {
    psVar1 = (short *)(param_1[8] + (ulong)*(uint *)(*param_1 + 8));
    if (*psVar1 == 1) {
      if (*(byte *)((long)psVar1 + 3) < 0x20) {
        *(byte *)((long)psVar1 + 3) = *(byte *)((long)psVar1 + 3) + 1;
      }
    }
    else {
      pcVar20 = (char *)(param_1[8] + (ulong)*(uint *)(psVar1 + 2));
      cVar5 = *(char *)param_1[2];
      if (*pcVar20 != cVar5) {
        do {
          pcVar21 = pcVar20;
          pcVar20 = pcVar21 + 6;
        } while (*pcVar20 != cVar5);
        if ((byte)pcVar21[1] <= (byte)pcVar21[7]) {
          uVar8 = *(undefined2 *)(pcVar21 + 10);
          uVar4 = *(undefined4 *)pcVar20;
          *(undefined4 *)pcVar20 = *(undefined4 *)pcVar21;
          *(undefined2 *)(pcVar21 + 10) = *(undefined2 *)(pcVar21 + 4);
          *(undefined4 *)pcVar21 = uVar4;
          *(undefined2 *)(pcVar21 + 4) = uVar8;
          pcVar20 = pcVar21;
        }
      }
      if ((byte)pcVar20[1] < 0x73) {
        pcVar20[1] = pcVar20[1] + 2;
        psVar1[1] = psVar1[1] + 2;
      }
    }
  }
  if ((int)param_1[3] == 0) {
    lVar17 = _Ppmd7_CreateSuccessors(param_1);
    *param_1 = lVar17;
    param_1[1] = lVar17;
    if (lVar17 == 0) goto LAB_100015074;
    *(int *)(param_1[2] + 2) = (int)lVar17 - (int)param_1[8];
  }
  else {
    puVar22 = (undefined1 *)param_1[0xb] + 1;
    *(undefined1 *)param_1[0xb] = *(undefined1 *)param_1[2];
    param_1[0xb] = (long)puVar22;
    if ((undefined1 *)param_1[0xc] <= puVar22) {
LAB_100015074:
      _Ppmd7_RestartModel(param_1);
      return;
    }
    lVar17 = param_1[8];
    uVar26 = (int)puVar22 - (int)lVar17;
    uVar29 = *(uint *)(param_1[2] + 2);
    if (uVar29 == 0) {
      *(uint *)(param_1[2] + 2) = uVar26;
      puVar27 = (ushort *)*param_1;
      uVar23 = (ulong)(uint)((int)puVar27 - (int)lVar17);
    }
    else {
      if (uVar29 <= uVar26) {
        lVar13 = _Ppmd7_CreateSuccessors(param_1);
        if (lVar13 == 0) goto LAB_100015074;
        lVar17 = param_1[8];
        uVar29 = (int)lVar13 - (int)lVar17;
      }
      uVar23 = (ulong)uVar29;
      puVar27 = (ushort *)*param_1;
      iVar19 = (int)param_1[3] + -1;
      *(int *)(param_1 + 3) = iVar19;
      if (iVar19 == 0) {
        param_1[0xb] = param_1[0xb] - (ulong)((ushort *)param_1[1] != puVar27);
        uVar26 = uVar29;
      }
    }
    puVar28 = (ushort *)param_1[1];
    *param_1 = lVar17 + uVar23;
    param_1[1] = lVar17 + uVar23;
    if (puVar28 != puVar27) {
      uVar9 = puVar27[1];
      uVar10 = *puVar27;
      bVar6 = *(byte *)(param_1[2] + 1);
      uVar29 = (uint)uVar10;
      do {
        uVar11 = *puVar28;
        if (uVar11 == 1) {
          puVar22 = (undefined1 *)_Ppmd7_AllocUnits(param_1,0);
          if (puVar22 == (undefined1 *)0x0) goto LAB_100015074;
          bVar7 = *(byte *)((long)puVar28 + 3);
          *puVar22 = (char)puVar28[1];
          *(ushort *)(puVar22 + 2) = puVar28[2];
          *(ushort *)(puVar22 + 4) = puVar28[3];
          *(int *)(puVar28 + 2) = (int)puVar22 - (int)param_1[8];
          bVar15 = bVar7 << 1;
          if (0x1d < bVar7) {
            bVar15 = 0x78;
          }
          puVar22[1] = bVar15;
          iVar19 = *(int *)((long)param_1 + 0x1c) + (uint)(bVar15 | 3 < uVar10);
        }
        else {
          if ((uVar11 & 1) == 0) {
            pbVar2 = (byte *)((long)param_1 + (ulong)(uVar11 >> 1) + 0xb0);
            bVar15 = pbVar2[-1];
            if ((uint)bVar15 != (uint)*pbVar2) {
              puVar14 = (undefined4 *)_Ppmd7_AllocUnits(param_1,bVar15 + 1);
              if (puVar14 == (undefined4 *)0x0) goto LAB_100015074;
              uVar18 = (uint)(uVar11 >> 1);
              lVar13 = param_1[8];
              uVar16 = *(uint *)(puVar28 + 2);
              lVar17 = lVar13;
              puVar24 = puVar14;
              do {
                puVar3 = (undefined4 *)(lVar17 + (ulong)uVar16);
                *puVar24 = *puVar3;
                puVar24[1] = puVar3[1];
                puVar24[2] = puVar3[2];
                puVar24 = puVar24 + 3;
                lVar17 = lVar17 + 0xc;
                uVar18 = uVar18 - 1;
              } while (uVar18 != 0);
              *(undefined4 *)(lVar13 + (ulong)uVar16) =
                   *(undefined4 *)((long)param_1 + (ulong)bVar15 * 4 + 0x130);
              *(uint *)((long)param_1 + (ulong)bVar15 * 4 + 0x130) = uVar16;
              *(int *)(puVar28 + 2) = (int)puVar14 - (int)lVar13;
            }
          }
          uVar16 = (uint)puVar28[1];
          iVar19 = 2;
          if ((uint)uVar11 << 3 < uVar16 ||
              uVar29 <= (uint)uVar11 * 4 && (uint)uVar11 * 4 != (uint)uVar10) {
            iVar19 = 0;
          }
          uVar18 = (uint)uVar11 * 2;
          if (uVar18 <= uVar10 && uVar29 != uVar18) {
            uVar16 = puVar28[1] + 1;
          }
          iVar19 = uVar16 + iVar19;
        }
        uVar18 = *(uint *)(puVar28 + 4);
        puVar22 = (undefined1 *)
                  (param_1[8] + (ulong)*(uint *)(puVar28 + 2) + (ulong)(uint)uVar11 * 6);
        uVar12 = (iVar19 * 2 + 0xc) * (uint)(byte)((undefined1 *)param_1[2])[1];
        uVar16 = ((uint)uVar9 - (uVar29 + bVar6)) + 1 + iVar19;
        *puVar22 = *(undefined1 *)param_1[2];
        *puVar28 = uVar11 + 1;
        *(short *)(puVar22 + 2) = (short)uVar26;
        *(short *)(puVar22 + 4) = (short)(uVar26 >> 0x10);
        sVar25 = 4;
        if (uVar16 * 9 <= uVar12) {
          sVar25 = 5;
        }
        if (uVar16 * 0xc <= uVar12) {
          sVar25 = sVar25 + 1;
        }
        if (uVar16 * 0xf <= uVar12) {
          sVar25 = sVar25 + 1;
        }
        sVar30 = 1;
        if (uVar16 < uVar12) {
          sVar30 = 2;
        }
        if (uVar16 * 4 <= uVar12) {
          sVar30 = sVar30 + 1;
        }
        uVar11 = sVar25 + (short)iVar19;
        if (uVar12 < uVar16 * 6) {
          sVar25 = sVar30;
          uVar11 = (short)iVar19 + 3;
        }
        puVar28[1] = uVar11;
        puVar22[1] = (char)sVar25;
        puVar28 = (ushort *)(param_1[8] + (ulong)uVar18);
      } while (puVar28 != puVar27);
    }
  }
  return;
}

