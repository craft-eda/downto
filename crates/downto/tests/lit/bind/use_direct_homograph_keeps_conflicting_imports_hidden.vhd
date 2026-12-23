-- Declarations of one designator that use clauses make potentially visible,
-- not all of them subprograms or literals, are none of them made directly
-- visible (LRM 12.4 c), also where a directly visible function of that
-- designator keeps the constant from being so (LRM 12.4 a): only the
-- architecture's own g is a candidate. GHDL 6.1.0 agrees; NVC 1.23.1
-- accepts the call as one to the function of pb.
-- RUN: downto bind --candidates e.vhd 2>&1 | FileCheck %s
-- CHECK: 476..477 g -> work.e(a).g@function
-- CHECK-NEXT: 478..479 r -> work.e(a).r@signal
-- CHECK-NOT: error
-- FILE: e.vhd
package pa is
  constant g : integer := 1;
end package;
package pb is
  type t is record v : integer; end record;
  function g(x : t) return integer;
end package;
package body pb is
  function g(x : t) return integer is begin return x.v; end function;
end package body;
use work.pa.all;
use work.pb.all;
entity e is end entity;
architecture a of e is
  function g(x : bit) return integer is begin return 0; end function;
  signal r : t;
  signal sig : integer;
begin
  sig <= g(r);
end architecture;
