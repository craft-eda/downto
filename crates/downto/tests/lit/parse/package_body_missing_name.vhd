package body is end;
entity ok is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 21..38 Entity ok
-- CHECK: input.vhd:12..12: error[DT0101]: expected an identifier
