-- Naming STD.STANDARD explicitly lists it among the dependencies.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps std.standard
-- FILE: e.vhd
use std.standard.all;
entity e is
end;
