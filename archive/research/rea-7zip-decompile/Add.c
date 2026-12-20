function Add @ 100048360


/* CObjectVector<NArchive::NCom::CItem>::Add(NArchive::NCom::CItem const&) */

ulong __thiscall
CObjectVector<NArchive::NCom::CItem>::Add(CObjectVector<NArchive::NCom::CItem> *this,CItem *param_1)

{
  uint uVar1;
  undefined8 *puVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  
  CRecordVector<unsigned_long_long>::ReserveOnePosition((CRecordVector<unsigned_long_long> *)this);
  puVar2 = operator_new(0x70);
  uVar3 = *(undefined8 *)(param_1 + 0x40);
  uVar5 = *(undefined8 *)(param_1 + 0x58);
  uVar4 = *(undefined8 *)(param_1 + 0x50);
  puVar2[9] = *(undefined8 *)(param_1 + 0x48);
  puVar2[8] = uVar3;
  puVar2[0xb] = uVar5;
  puVar2[10] = uVar4;
  uVar3 = *(undefined8 *)(param_1 + 0x60);
  puVar2[0xd] = *(undefined8 *)(param_1 + 0x68);
  puVar2[0xc] = uVar3;
  uVar3 = *(undefined8 *)param_1;
  uVar5 = *(undefined8 *)(param_1 + 0x18);
  uVar4 = *(undefined8 *)(param_1 + 0x10);
  puVar2[1] = *(undefined8 *)(param_1 + 8);
  *puVar2 = uVar3;
  puVar2[3] = uVar5;
  puVar2[2] = uVar4;
  uVar5 = *(undefined8 *)(param_1 + 0x20);
  uVar4 = *(undefined8 *)(param_1 + 0x38);
  uVar3 = *(undefined8 *)(param_1 + 0x30);
  puVar2[5] = *(undefined8 *)(param_1 + 0x28);
  puVar2[4] = uVar5;
  puVar2[7] = uVar4;
  puVar2[6] = uVar3;
  uVar1 = *(uint *)(this + 8);
  *(uint *)(this + 8) = uVar1 + 1;
  *(undefined8 **)(*(long *)this + (ulong)uVar1 * 8) = puVar2;
  return (ulong)uVar1;
}

