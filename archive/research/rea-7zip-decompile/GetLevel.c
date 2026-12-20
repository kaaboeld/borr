function GetLevel @ 100038900
requested GetLevel


/* CMethodProps::GetLevel() const */

uint __thiscall CMethodProps::GetLevel(CMethodProps *this)

{
  uint uVar1;
  long lVar2;
  ulong uVar3;
  
  uVar3 = (ulong)*(uint *)(this + 8);
  if (*(uint *)(this + 8) != 0) {
    do {
      uVar3 = uVar3 - 1;
      if (**(int **)(*(long *)this + (uVar3 & 0xffffffff) * 8) == 0xf) {
        if ((int)uVar3 < 0) {
          return 5;
        }
        lVar2 = *(long *)(*(long *)this + (uVar3 & 0x7fffffff) * 8);
        uVar1 = 9;
        if ((*(short *)(lVar2 + 8) == 0x13) && (uVar1 = *(uint *)(lVar2 + 0x10), 8 < uVar1)) {
          uVar1 = 9;
        }
        return uVar1;
      }
    } while (uVar3 != 0);
  }
  return 5;
}

