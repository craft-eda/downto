-- A secondary unit without its primary unit is listed under a missing header.
-- RUN: not downto units a.vhd 2>&1 | FileCheck %s
-- CHECK: work.ghost missing
-- CHECK-NEXT: arch rtl a.vhd:0..52
-- CHECK-NEXT: order work.ghost(rtl)
-- CHECK-NEXT: a.vhd:20..25: error[DT0202]: no design unit work.ghost
-- FILE: a.vhd
architecture rtl of ghost is
begin
end architecture;
