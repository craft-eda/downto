-- A context reference must name an existing context declaration (LRM 13.4).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 13..17 nope -> unresolved
-- CHECK: e.vhd:13..17: error[DT0202]: no design unit work.nope
-- CHECK-NOT: error
-- FILE: e.vhd
context work.nope;
entity e is
end entity;
