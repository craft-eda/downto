-- --assume-lib still serves libraries that are not bundled.
-- RUN: downto units --assume-lib vendor e.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps vendor.cells
-- CHECK-NEXT: external vendor.cells
-- FILE: e.vhd
library vendor;
use vendor.cells.all;
entity e is
end;
