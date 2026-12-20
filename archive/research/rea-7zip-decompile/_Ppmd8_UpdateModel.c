function _Ppmd8_UpdateModel @ 1000172e0


void _Ppmd8_UpdateModel(long *param_1)

{
  undefined4 *puVar1;
  undefined4 *puVar2;
  uint uVar3;
  undefined4 uVar4;
  byte bVar5;
  byte bVar6;
  byte bVar7;
  byte bVar8;
  byte bVar9;
  ushort uVar10;
  uint uVar11;
  short sVar12;
  char *pcVar13;
  undefined4 *puVar14;
  byte bVar15;
  undefined2 uVar16;
  uint uVar17;
  byte *pbVar18;
  undefined1 *puVar19;
  long lVar20;
  undefined2 uVar21;
  int iVar22;
  ulong uVar23;
  undefined4 *puVar24;
  short sVar25;
  short sVar26;
  byte *pbVar27;
  uint uVar28;
  char *pcVar29;
  uint uVar30;
  long lVar31;
  ulong uVar32;
  
  pbVar18 = (byte *)param_1[2];
  uVar17 = *(uint *)(pbVar18 + 2);
  uVar32 = (ulong)uVar17;
  bVar5 = pbVar18[1];
  bVar6 = *pbVar18;
  if ((bVar5 < 0x1f) && (*(uint *)(*param_1 + 8) != 0)) {
    pcVar13 = (char *)(param_1[8] + (ulong)*(uint *)(*param_1 + 8));
    if (*pcVar13 == '\0') {
      pbVar18 = (byte *)(pcVar13 + 2);
      if ((byte)pcVar13[3] < 0x20) {
        pcVar13[3] = pcVar13[3] + 1;
      }
    }
    else {
      pbVar18 = (byte *)(param_1[8] + (ulong)*(uint *)(pcVar13 + 4));
      if (*pbVar18 != bVar6) {
        do {
          pbVar27 = pbVar18;
          pbVar18 = pbVar27 + 6;
        } while (*pbVar18 != bVar6);
        if (pbVar27[1] <= pbVar27[7]) {
          uVar16 = *(undefined2 *)(pbVar27 + 10);
          uVar4 = *(undefined4 *)pbVar18;
          *(undefined4 *)pbVar18 = *(undefined4 *)pbVar27;
          *(undefined2 *)(pbVar27 + 10) = *(undefined2 *)(pbVar27 + 4);
          *(undefined4 *)pbVar27 = uVar4;
          *(undefined2 *)(pbVar27 + 4) = uVar16;
          pbVar18 = pbVar27;
        }
      }
      if (pbVar18[1] < 0x73) {
        pbVar18[1] = pbVar18[1] + 2;
        *(short *)(pcVar13 + 2) = *(short *)(pcVar13 + 2) + 2;
      }
    }
  }
  else {
    pbVar18 = (byte *)0x0;
  }
  pbVar27 = (byte *)param_1[1];
  if ((int)param_1[3] == 0 && uVar17 != 0) {
    lVar31 = _Ppmd8_CreateSuccessors(param_1,1,pbVar18,*param_1);
    if (lVar31 == 0) {
      *(undefined4 *)(param_1[2] + 2) = 0;
      goto LAB_100017468;
    }
    *(int *)(param_1[2] + 2) = (int)lVar31 - (int)param_1[8];
    *param_1 = lVar31;
    param_1[1] = lVar31;
  }
  else {
    puVar19 = (undefined1 *)param_1[0xb] + 1;
    *(undefined1 *)param_1[0xb] = *(undefined1 *)param_1[2];
    param_1[0xb] = (long)puVar19;
    if ((undefined1 *)param_1[0xc] <= puVar19) {
LAB_100017468:
      _RestoreModel(param_1,pbVar27);
      return;
    }
    lVar31 = (long)puVar19 - param_1[8];
    uVar30 = (uint)lVar31;
    if (uVar17 == 0) {
      pcVar29 = (char *)*param_1;
      *(uint *)(param_1[2] + 2) = uVar30;
      pcVar13 = pcVar29;
      while( true ) {
        *(int *)(param_1 + 3) = (int)param_1[3] + 1;
        if (pbVar18 == (byte *)0x0) {
          if (*(uint *)(pcVar13 + 8) == 0) goto LAB_100017428;
          pcVar13 = (char *)(param_1[8] + (ulong)*(uint *)(pcVar13 + 8));
          if (*pcVar13 == '\0') {
            pbVar18 = (byte *)(pcVar13 + 2);
            bVar7 = pcVar13[3];
            if (bVar7 < 0x20) {
              bVar7 = bVar7 + 1;
            }
            pcVar13[3] = bVar7;
          }
          else {
            pbVar18 = (byte *)(param_1[8] + (ulong)*(uint *)(pcVar13 + 4));
            bVar7 = *pbVar18;
            while (bVar7 != *(byte *)param_1[2]) {
              pbVar18 = pbVar18 + 6;
              bVar7 = *pbVar18;
            }
            if (pbVar18[1] < 0x73) {
              pbVar18[1] = pbVar18[1] + 2;
              *(short *)(pcVar13 + 2) = *(short *)(pcVar13 + 2) + 2;
            }
          }
        }
        else {
          pcVar13 = (char *)(param_1[8] + (ulong)*(uint *)(pcVar13 + 8));
        }
        uVar16 = (undefined2)*(uint *)(pbVar18 + 2);
        uVar21 = *(undefined2 *)(pbVar18 + 4);
        uVar17 = *(uint *)(pbVar18 + 2);
        if (uVar17 != 0) break;
        *(short *)(pbVar18 + 2) = (short)lVar31;
        *(short *)(pbVar18 + 4) = (short)((ulong)lVar31 >> 0x10);
        pbVar18 = (byte *)0x0;
      }
      if (uVar17 <= uVar30) {
        lVar20 = param_1[2];
        param_1[2] = (long)pbVar18;
        lVar31 = _Ppmd8_CreateSuccessors(param_1,0,0);
        if (lVar31 == 0) {
          uVar17 = 0;
          iVar22 = 0;
        }
        else {
          uVar17 = (uint)(lVar31 - param_1[8]);
          iVar22 = (int)((ulong)(lVar31 - param_1[8]) >> 0x10);
        }
        uVar16 = (undefined2)uVar17;
        *(undefined2 *)(pbVar18 + 2) = uVar16;
        uVar21 = (undefined2)iVar22;
        *(undefined2 *)(pbVar18 + 4) = uVar21;
        param_1[2] = lVar20;
        uVar17 = uVar17 & 0xffff | iVar22 << 0x10;
      }
      uVar32 = (ulong)uVar17;
      if (((int)param_1[3] == 1) && (pcVar29 == (char *)param_1[1])) {
        lVar31 = param_1[2];
        *(undefined2 *)(lVar31 + 2) = uVar16;
        *(undefined2 *)(lVar31 + 4) = uVar21;
        param_1[0xb] = param_1[0xb] + -1;
      }
      if (uVar17 == 0) goto LAB_100017468;
    }
    else if ((undefined1 *)(param_1[8] + (ulong)uVar17) < (undefined1 *)param_1[0xc]) {
      pcVar13 = (char *)_Ppmd8_CreateSuccessors(param_1,0,pbVar18,*param_1);
      if (pcVar13 == (char *)0x0) goto LAB_100017468;
LAB_100017428:
      uVar32 = (ulong)(uint)((int)pcVar13 - (int)param_1[8]);
    }
    pbVar18 = (byte *)*param_1;
    iVar22 = (int)param_1[3] + -1;
    *(int *)(param_1 + 3) = iVar22;
    if (iVar22 == 0) {
      param_1[0xb] = param_1[0xb] - (ulong)((byte *)param_1[1] != pbVar18);
      uVar30 = (uint)uVar32;
    }
    if (pbVar27 == pbVar18) {
      lVar31 = param_1[8];
    }
    else {
      bVar7 = *pbVar18;
      uVar10 = *(ushort *)(pbVar18 + 2);
      do {
        bVar8 = *pbVar27;
        if (bVar8 == 0) {
          pbVar18 = (byte *)_Ppmd8_AllocUnits(param_1,0);
          if (pbVar18 == (byte *)0x0) goto LAB_100017468;
          bVar9 = pbVar27[3];
          *pbVar18 = pbVar27[2];
          *(undefined2 *)(pbVar18 + 2) = *(undefined2 *)(pbVar27 + 4);
          *(undefined2 *)(pbVar18 + 4) = *(undefined2 *)(pbVar27 + 6);
          *(int *)(pbVar27 + 4) = (int)pbVar18 - (int)param_1[8];
          bVar15 = bVar9 << 1;
          if (0x1d < bVar9) {
            bVar15 = 0x78;
          }
          pbVar18[1] = bVar15;
          uVar17 = *(int *)((long)param_1 + 0x1c) + (uint)(bVar15 | 2 < bVar7);
        }
        else {
          if ((bVar8 & 1) != 0) {
            uVar23 = (ulong)bVar8 + 1;
            pbVar18 = (byte *)((long)param_1 + (uVar23 >> 1) + 0xa8);
            bVar15 = pbVar18[-1];
            if ((uint)bVar15 != (uint)*pbVar18) {
              puVar14 = (undefined4 *)_Ppmd8_AllocUnits(param_1,bVar15 + 1);
              if (puVar14 == (undefined4 *)0x0) goto LAB_100017468;
              uVar23 = uVar23 >> 1;
              lVar20 = param_1[8];
              uVar17 = *(uint *)(pbVar27 + 4);
              puVar1 = (undefined4 *)(lVar20 + (ulong)uVar17);
              lVar31 = lVar20;
              puVar24 = puVar14;
              do {
                puVar2 = (undefined4 *)(lVar31 + (ulong)uVar17);
                *puVar24 = *puVar2;
                puVar24[1] = puVar2[1];
                puVar24[2] = puVar2[2];
                puVar24 = puVar24 + 3;
                lVar31 = lVar31 + 0xc;
                uVar28 = (int)uVar23 - 1;
                uVar23 = (ulong)uVar28;
              } while (uVar28 != 0);
              *puVar1 = 0xffffffff;
              uVar28 = (uint)bVar15;
              puVar1[1] = *(undefined4 *)((long)param_1 + (ulong)bVar15 * 4 + 0x128);
              puVar1[2] = (uint)*(byte *)((long)param_1 + (ulong)uVar28 + 0x80);
              *(uint *)((long)param_1 + (ulong)uVar28 * 4 + 0x128) = uVar17;
              *(int *)((long)param_1 + (ulong)bVar15 * 4 + 0x1c0) =
                   *(int *)((long)param_1 + (ulong)uVar28 * 4 + 0x1c0) + 1;
              *(int *)(pbVar27 + 4) = (int)puVar14 - (int)lVar20;
            }
          }
          uVar17 = (uint)*(ushort *)(pbVar27 + 2);
          if ((uint)bVar8 * 3 + 1 < (uint)bVar7) {
            uVar17 = uVar17 + 1;
          }
        }
        uVar3 = *(uint *)(pbVar27 + 8);
        lVar31 = param_1[8] + (ulong)*(uint *)(pbVar27 + 4) + (ulong)bVar8 * 6;
        uVar11 = (uVar17 * 2 + 0xc) * (uint)bVar5;
        uVar28 = ((uint)uVar10 - ((uint)bVar5 + (uint)bVar7)) + uVar17;
        *(byte *)(lVar31 + 6) = bVar6;
        *pbVar27 = bVar8 + 1;
        *(short *)(lVar31 + 8) = (short)uVar30;
        *(short *)(lVar31 + 10) = (short)(uVar30 >> 0x10);
        pbVar27[1] = pbVar27[1] | (byte)(bVar6 + 0xc0 >> 5) & 8;
        sVar25 = 4;
        if (uVar28 * 9 < uVar11) {
          sVar25 = 5;
        }
        if (uVar28 * 0xc < uVar11) {
          sVar25 = sVar25 + 1;
        }
        if (uVar28 * 0xf < uVar11) {
          sVar25 = sVar25 + 1;
        }
        sVar26 = 1;
        if (uVar28 < uVar11) {
          sVar26 = 2;
        }
        if (uVar28 * 4 <= uVar11) {
          sVar26 = sVar26 + 1;
        }
        sVar12 = sVar25 + (short)uVar17;
        if (uVar11 < uVar28 * 6) {
          sVar25 = sVar26;
          sVar12 = (short)uVar17 + 4;
        }
        *(short *)(pbVar27 + 2) = sVar12;
        *(char *)(lVar31 + 7) = (char)sVar25;
        lVar31 = param_1[8];
        pbVar27 = (byte *)(lVar31 + (ulong)uVar3);
      } while (pbVar27 != (byte *)*param_1);
    }
    *param_1 = lVar31 + uVar32;
    param_1[1] = lVar31 + uVar32;
  }
  return;
}

