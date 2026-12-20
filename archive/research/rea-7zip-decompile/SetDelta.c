function SetDelta @ 1000a39dc
requested SetDelta


/* NArchive::N7z::CFilterMode::SetDelta() */

void __thiscall NArchive::N7z::CFilterMode::SetDelta(CFilterMode *this)

{
  int iVar1;
  undefined4 uVar2;
  
  iVar1 = *(int *)this;
  if (iVar1 < 0x3030205) {
    if (iVar1 < 0x3030103) {
      if (iVar1 == 10) goto LAB_1000a3aa8;
      if (iVar1 == 0xb) goto LAB_1000a3a54;
    }
    else if (iVar1 == 0x3030103 || iVar1 == 0x303011b) {
      uVar2 = 1;
      goto LAB_1000a3aac;
    }
LAB_1000a3ab4:
    uVar2 = 0;
  }
  else {
    if (iVar1 < 0x3030501) {
      if (iVar1 != 0x3030205) {
        if (iVar1 == 0x3030401) {
          uVar2 = 0x10;
          goto LAB_1000a3aac;
        }
        goto LAB_1000a3ab4;
      }
    }
    else if (iVar1 != 0x3030805) {
      if (iVar1 == 0x3030701) {
LAB_1000a3a54:
        uVar2 = 2;
        goto LAB_1000a3aac;
      }
      if (iVar1 != 0x3030501) goto LAB_1000a3ab4;
    }
LAB_1000a3aa8:
    uVar2 = 4;
  }
LAB_1000a3aac:
  *(undefined4 *)(this + 4) = uVar2;
  return;
}

