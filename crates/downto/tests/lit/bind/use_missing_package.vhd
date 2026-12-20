-- The prefix of a use clause must denote a library unit that exists
-- (LRM 12.4, 13.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 9..14 nopkg -> unresolved
-- CHECK: e.vhd:9..14: error[DT0202]: no design unit work.nopkg
-- CHECK-NOT: error
-- FILE: e.vhd
use work.nopkg.all;
entity e is
end entity;
