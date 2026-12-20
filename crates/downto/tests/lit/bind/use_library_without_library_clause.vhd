-- A library logical name other than STD and WORK is visible only through a
-- library clause (LRM 13.2).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 4..8 util -> unresolved
-- CHECK: e.vhd:4..8: error[DT0200]: library util is not visible here
-- CHECK-NOT: error
-- FILE: e.vhd
use util.p.all;
entity e is
end entity;
