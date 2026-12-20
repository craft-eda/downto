-- Other libraries are still checked.
-- RUN: not downto units --assume-lib vendor e.vhd 2>&1 | FileCheck %s
-- CHECK: external vendor.ram
-- CHECK: e.vhd:51..52: error[DT0202]: no design unit util.p
-- FILE: e.vhd
library vendor, util;
use vendor.ram.all;
use util.p.all;
entity e is
end;
