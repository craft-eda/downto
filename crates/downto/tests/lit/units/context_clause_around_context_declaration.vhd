-- A context clause before an entity and the clauses inside a context declaration
-- are legal next to each other (LRM 13.1, 13.3).
-- RUN: downto units t.vhd 2>&1 | FileCheck %s
-- CHECK: bundled ieee.std_logic_1164
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
context c is
  library ieee;
  use ieee.std_logic_1164.all;
end context;
library ieee;
use ieee.std_logic_1164.all;
context work.c;
entity e is
end;
