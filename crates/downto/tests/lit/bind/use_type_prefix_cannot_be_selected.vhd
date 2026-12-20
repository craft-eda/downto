-- Only a library or package may prefix `.all` in a use clause (LRM 12.4);
-- a type cannot.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 17..20 bit -> std.standard.bit@type
-- CHECK: e.vhd:17..20: error[DT0215]: type bit is not a package or library
-- CHECK-NOT: error
-- FILE: e.vhd
use std.standard.bit.all;
entity e is
end entity;
