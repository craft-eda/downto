-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= subprogram 1(i) : type 0
-- CHECK-NEXT: subprogram 0: function work.top(rtl).ff[std.standard.integer return std.standard.integer].p.y.x.f[std.standard.integer return std.standard.integer] return type 0 in subprogram 1 at
-- CHECK-NEXT: parameter m : constant in type 0 at
-- CHECK-NEXT: return value (m + 1) : type 2
-- CHECK-NEXT: subprogram 1: function work.top(rtl).ff[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant w of work.top(rtl).ff[std.standard.integer return std.standard.integer].p : type 1 = 10 at
-- CHECK-NEXT: constant v of work.top(rtl).ff[std.standard.integer return std.standard.integer].p.y : type 1 = 2 at
-- CHECK-NEXT: constant u of work.top(rtl).ff[std.standard.integer return std.standard.integer].p.y.x : type 1 = 1 at
-- CHECK-NEXT: constant u of work.top(rtl).ff[std.standard.integer return std.standard.integer].p(body).z : type 1 = 12 at
-- CHECK-NEXT: return value subprogram 0(n) : type 0
-- CHECK-NOT: warning

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  function ff(n : integer) return integer is
    package g1 is
      generic (w : natural);
      subtype s is integer range w to 90;
      package g2 is
        generic (v : natural);
        subtype r is s range s'left + v to 80;
        package g3 is
          generic (u : natural);
          alias a is r;
          function f(m : integer) return integer;
        end package;
        package x is new g3 generic map (u => 1);
      end package;
      package y is new g2 generic map (v => 2);
    end package;
    package body g1 is
      package body g2 is
        package body g3 is
          function f(m : integer) return integer is begin return m + u; end;
        end package body;
      end package body;
      package z is new y.g3 generic map (u => y.x.a'left);
    end package body;
    package p is new g1 generic map (w => 10);
  begin
    return p.y.x.f(n);
  end;
begin
  o <= ff(i);
end architecture;
