function _RangeEnc_FlushStream @ 100012298


void _RangeEnc_FlushStream(long param_1)

{
  long lVar1;
  long lVar2;
  
  lVar2 = *(long *)(param_1 + 0x18) - *(long *)(param_1 + 0x28);
  if ((*(int *)(param_1 + 0x40) == 0) &&
     (lVar1 = (*(code *)**(undefined8 **)(param_1 + 0x30))
                        (*(undefined8 **)(param_1 + 0x30),*(long *)(param_1 + 0x28),lVar2),
     lVar2 != lVar1)) {
    *(undefined4 *)(param_1 + 0x40) = 9;
  }
  *(long *)(param_1 + 0x38) = *(long *)(param_1 + 0x38) + lVar2;
  *(undefined8 *)(param_1 + 0x18) = *(undefined8 *)(param_1 + 0x28);
  return;
}

