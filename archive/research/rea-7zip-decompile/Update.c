function Update @ 1000273b4


/* CCrcHasher::Update(void const*, unsigned int) */

void __thiscall CCrcHasher::Update(CCrcHasher *this,void *param_1,uint param_2)

{
  undefined4 uVar1;
  
  uVar1 = (**(code **)(this + 0x18))(*(undefined4 *)(this + 0x14),param_1,param_2);
  *(undefined4 *)(this + 0x14) = uVar1;
  return;
}

