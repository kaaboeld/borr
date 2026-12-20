function Set @ 100028020


/* CMap32::Set(unsigned int, unsigned int) */

undefined8 __thiscall CMap32::Set(CMap32 *this,uint param_1,uint param_2)

{
  ushort uVar1;
  undefined2 uVar2;
  uint *puVar3;
  undefined8 *puVar4;
  short sVar5;
  uint *puVar6;
  ulong uVar7;
  uint uVar8;
  ulong uVar9;
  undefined2 *puVar10;
  uint uVar11;
  uint uVar12;
  uint uVar13;
  uint uVar14;
  ulong uVar15;
  ushort uVar16;
  uint uStack_74;
  undefined8 uStack_70;
  undefined4 local_68;
  short sStack_64;
  undefined2 uStack_62;
  undefined8 local_60;
  undefined8 uStack_58;
  uint local_50;
  
  if (*(int *)(this + 8) == 0) {
    CRecordVector<CMap32::CNode>::ReserveOnePosition((CRecordVector<CMap32::CNode> *)this);
    uVar11 = *(uint *)(this + 8);
    *(uint *)(this + 8) = uVar11 + 1;
    puVar6 = (uint *)(*(long *)this + (ulong)uVar11 * 0x18);
    *puVar6 = param_1;
    puVar6[1] = param_1;
    puVar6[2] = param_1;
    puVar6[3] = param_2;
    puVar6[4] = param_2;
    *(undefined2 *)(puVar6 + 5) = 0x20;
    *(undefined2 *)((long)puVar6 + 0x16) = 0x101;
    return 0;
  }
  if (*(int *)(this + 8) == 1) {
    puVar6 = *(uint **)this;
    if ((short)puVar6[5] == 0x20) {
      if (param_1 == *puVar6) {
        puVar6[3] = param_2;
        puVar6[4] = param_2;
        return 1;
      }
      uVar11 = 0x20;
      do {
        uVar11 = uVar11 - 1;
        uVar14 = param_1 >> (ulong)(uVar11 & 0x1f) & 1;
      } while (uVar14 == (*puVar6 >> (ulong)(uVar11 & 0x1f) & 1));
      *(short *)(puVar6 + 5) = 0x1f - (short)uVar11;
      puVar6[(ulong)uVar14 + 3] = param_2;
      puVar6[(ulong)uVar14 + 1] = param_1;
      return 0;
    }
  }
  else {
    puVar6 = *(uint **)this;
  }
  uVar7 = 0;
  uVar11 = 0x20;
  do {
    puVar3 = puVar6 + uVar7 * 6;
    uVar1 = (ushort)puVar3[5];
    uVar14 = uVar11 - uVar1;
    if (uVar14 != 0x20) {
      uVar12 = param_1 >> (ulong)(uVar14 & 0x1f);
      if (uVar1 == 0x20) {
        uVar8 = *puVar3;
        uVar13 = uVar8 >> (ulong)(uVar14 & 0x1f);
      }
      else {
        uVar13 = -1 << (ulong)(uVar1 & 0x1f);
        uVar12 = uVar12 & (uVar13 ^ 0xffffffff);
        uVar8 = *puVar3;
        uVar13 = uVar8 >> (ulong)(uVar14 & 0x1f) & (uVar13 ^ 0xffffffff);
      }
      uVar16 = uVar1;
      if (uVar12 != uVar13) {
        do {
          uVar11 = uVar11 - 1;
          uVar16 = uVar16 - 1;
          uVar7 = (ulong)(param_1 >> (ulong)(uVar11 & 0x1f)) & 1;
        } while ((uint)uVar7 == (uVar8 >> (ulong)(uVar11 & 0x1f) & 1));
        uStack_58 = *(undefined8 *)(puVar3 + 2);
        local_60 = *(undefined8 *)puVar3;
        local_50 = puVar3[4];
        puVar10 = (undefined2 *)((long)puVar3 + 0x16);
        uVar2 = *puVar10;
        *(ushort *)(puVar3 + 5) = ~uVar16 + uVar1;
        puVar3[uVar7 + 3] = param_2;
        *(undefined1 *)((long)puVar10 + uVar7) = 1;
        *(undefined1 *)((long)puVar10 + (uVar7 ^ 1)) = 0;
        puVar3[uVar7 + 1] = param_1;
        puVar3[(uVar7 ^ 1) + 1] = *(uint *)(this + 8);
        CRecordVector<CMap32::CNode>::ReserveOnePosition((CRecordVector<CMap32::CNode> *)this);
        uVar11 = *(uint *)(this + 8);
        *(uint *)(this + 8) = uVar11 + 1;
        puVar4 = (undefined8 *)(*(long *)this + (ulong)uVar11 * 0x18);
        puVar4[1] = uStack_58;
        *puVar4 = local_60;
        *(uint *)(puVar4 + 2) = local_50;
        *(ushort *)((long)puVar4 + 0x14) = uVar16;
        *(undefined2 *)((long)puVar4 + 0x16) = uVar2;
        return 0;
      }
    }
    uVar11 = uVar14 - 1;
    uVar9 = (ulong)(param_1 >> (ulong)(uVar11 & 0x1f)) & 1;
    uVar12 = puVar3[uVar9 + 1];
    uVar7 = (ulong)uVar12;
    if (*(char *)((long)puVar3 + uVar9 + 0x16) != '\0') {
      if (param_1 == uVar12) {
        puVar3[uVar9 + 3] = param_2;
        return 1;
      }
      uVar14 = uVar14 - 2;
      sVar5 = -1;
      do {
        uVar7 = (ulong)(param_1 >> (ulong)(uVar14 & 0x1f)) & 1;
        uVar11 = uVar14 & 0x1f;
        uVar14 = uVar14 - 1;
        sVar5 = sVar5 + 1;
      } while ((uint)uVar7 == (uVar12 >> (ulong)uVar11 & 1));
      *(uint *)((long)&uStack_70 + uVar7 * 4 + 4) = param_2;
      uVar15 = uVar7 ^ 1;
      *(uint *)((long)&uStack_70 + uVar15 * 4 + 4) = puVar3[uVar9 + 3];
      *(undefined1 *)((ulong)&uStack_62 | uVar15) = 1;
      *(undefined1 *)((ulong)&uStack_62 | uVar7) = 1;
      (&uStack_74)[uVar7] = param_1;
      (&uStack_74)[uVar15] = uVar12;
      *(undefined1 *)((long)puVar3 + uVar9 + 0x16) = 0;
      puVar3[uVar9 + 1] = *(uint *)(this + 8);
      sStack_64 = sVar5;
      CRecordVector<CMap32::CNode>::ReserveOnePosition((CRecordVector<CMap32::CNode> *)this);
      uVar11 = *(uint *)(this + 8);
      *(uint *)(this + 8) = uVar11 + 1;
      puVar4 = (undefined8 *)(*(long *)this + (ulong)uVar11 * 0x18);
      puVar4[1] = uStack_70;
      *puVar4 = CONCAT44(uStack_74,uVar12);
      puVar4[2] = CONCAT26(uStack_62,CONCAT24(sStack_64,local_68));
      return 0;
    }
  } while( true );
}

