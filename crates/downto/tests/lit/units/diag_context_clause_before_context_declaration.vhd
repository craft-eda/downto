-- The context clause of the design unit of a context declaration is empty (LRM
-- 13.1): neither a library or use clause nor a context reference precedes it.
-- The clauses before it belong to no other unit.
-- RUN: not downto units t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:0..42: error[DT0226]: the context clause before context declaration c must be empty (LRM 13.1)
-- CHECK-NEXT: t.vhd:85..100: error[DT0226]: the context clause before context declaration d must be empty (LRM 13.1)
-- CHECK-NOT: error
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
context c is
  library ieee;
end context;
context work.c;
context d is
  library ieee;
end context;
