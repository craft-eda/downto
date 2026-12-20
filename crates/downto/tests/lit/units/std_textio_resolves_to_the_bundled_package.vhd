-- STD.TEXTIO needs no library clause and resolves to the bundled package.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: bundled std.textio
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps std.textio
-- CHECK-NOT: external
-- FILE: e.vhd
use std.textio.all;
entity e is
end;
