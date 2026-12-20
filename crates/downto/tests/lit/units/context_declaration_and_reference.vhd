-- A context reference makes the context's libraries visible to later items.
-- RUN: downto units ctx.vhd e.vhd | FileCheck %s
-- CHECK: bundled ieee.std_logic_1164
-- CHECK-NEXT: bundled std.standard
-- CHECK-NEXT: bundled std.textio
-- CHECK-NEXT: work.ctx context ctx.vhd:0..74
-- CHECK-NEXT: deps ieee.std_logic_1164
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps ieee.std_logic_1164 work.ctx
-- CHECK-NEXT: order work.ctx
-- CHECK-NEXT: order work.e
-- FILE: ctx.vhd
context ctx is
  library ieee;
  use ieee.std_logic_1164.all;
end context;
-- FILE: e.vhd
context work.ctx;
use ieee.std_logic_1164.std_ulogic;
entity e is
end;
