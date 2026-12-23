-- The twin of conflicting imports beside a direct homograph: a function a
-- use clause makes potentially visible joins the architecture's function of
-- the same designator, since their profiles differ (LRM 12.4).
-- RUN: downto bind --candidates e.vhd 2>&1 | FileCheck %s
-- CHECK: 476..477 g -> overloaded(2)
-- CHECK-NEXT: work.e(a).g@function
-- CHECK-NEXT: work.pb.g@function
-- CHECK-NOT: error
-- FILE: e.vhd
package pa is
  constant k : integer := 1;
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
