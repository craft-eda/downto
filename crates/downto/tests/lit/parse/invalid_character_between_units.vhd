entity e is end;
€ entity ok is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 0..16 Entity e
-- CHECK-NEXT: 21..38 Entity ok
-- CHECK: input.vhd:17..20: error[DT0001]: character outside the VHDL character set
