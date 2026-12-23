-- Two library package bodies where the body of pb calls its own g, which
-- calls pa.f only under a condition elaboration does not take, and the
-- body of pa reads the deferred constant d of pb. Only the read needs a
-- body first (LRM 4.8, 14.2): the body of pb is elaborated before the
-- read, and both constants have their values.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 4
-- CHECK-NEXT:     constant r2 : integer = 5
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package pb is
  constant d : integer;
end package;
package pa is
  function f return integer;
  constant e : integer;
end package;
package body pb is
  constant c1 : integer := << constant .top.u.c : integer >>;
  function g (x : integer) return integer is begin if x > 100 then return work.pa.f; end if; return x; end function;
  constant d : integer := g(c1);
end package body;
package body pa is
  function f return integer is begin return 7; end function;
  constant e : integer := work.pb.d + 1;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.pb.d;
  constant r2 : integer := work.pa.e;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
