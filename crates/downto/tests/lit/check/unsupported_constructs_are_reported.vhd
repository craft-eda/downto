entity e is
  port (a : in bit);
  constant n : integer := 3;
  signal s : bit;
end;
architecture rtl of e is
  constant m : integer := 1;
begin
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 59..60 Literal : integer
-- CHECK-NEXT: input.vhd:14..18: error[DT0307]: interface outside the checked subset
-- CHECK-NEXT: input.vhd:64..70: error[DT0307]: declaration outside the checked subset
-- CHECK-NEXT: input.vhd:112..120: error[DT0307]: declaration outside the checked subset
-- CHECK-NOT: error
