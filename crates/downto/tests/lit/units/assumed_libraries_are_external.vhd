-- With --assume-lib, missing units of those libraries are listed as external, exit status 0.
-- RUN: downto units --assume-lib vendor --assume-lib=cells e.vhd | FileCheck %s
-- CHECK: work.e entity
-- CHECK-NEXT: deps cells.inv vendor.pll vendor.ram
-- CHECK-NEXT: external cells.inv
-- CHECK-NEXT: external vendor.pll
-- CHECK-NEXT: external vendor.ram
-- CHECK-NEXT: order work.e
-- FILE: e.vhd
library vendor, cells;
use vendor.ram.all;
use vendor.pll.all;
use cells.inv.all;
entity e is
end;
