function _Ppmd7_Init @ 100014b14


void _Ppmd7_Init(long param_1,undefined4 param_2)

{
  *(undefined4 *)(param_1 + 0x24) = param_2;
  _Ppmd7_RestartModel();
  return;
}

