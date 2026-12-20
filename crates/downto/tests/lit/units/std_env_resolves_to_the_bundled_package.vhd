-- STD.ENV is bundled too.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: bundled std.env
-- CHECK-NEXT: bundled std.standard
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps std.env
-- FILE: e.vhd
use std.env.all;
entity e is
end;
