-- A context declaration naming IEEE packages; the unit referencing it reaches them.
-- RUN: downto units ctx.vhd e.vhd | FileCheck %s
-- CHECK: bundled ieee.numeric_std
-- CHECK-NEXT: bundled ieee.std_logic_1164
-- CHECK-NEXT: bundled std.standard
-- CHECK-NEXT: bundled std.textio
-- CHECK-NEXT: work.ctx context ctx.vhd:0..102
-- CHECK-NEXT: deps ieee.numeric_std ieee.std_logic_1164
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps ieee.numeric_std ieee.std_logic_1164 work.ctx
-- CHECK-NEXT: order work.ctx
-- CHECK-NEXT: order work.e
-- FILE: ctx.vhd
context ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
end context;
-- FILE: e.vhd
context work.ctx;
use ieee.numeric_std.unsigned;
entity e is
end;
