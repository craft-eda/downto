-- A use clause inside package q makes p's declarations visible only within q;
-- `use work.q.all` imports q's own declarations, not p's (LRM 12.4).
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 169..170 d -> work.q.d@constant
-- CHECK: 183..184 c -> unresolved
-- CHECK: e.vhd:183..184: error[DT0206]: c is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
package q is
  use work.p.all;
  constant d : bit := c;
end package;
use work.q.all;
entity e is
  port (x : bit := d; y : bit := c);
end entity;
