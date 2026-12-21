-- Method calls take part in overload resolution like other calls: as
-- operands, through overloads that differ in their parameters and result,
-- as case selectors and in ranges (LRM 4.5, 8.3, 12.5).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 735..741 0 to 7 : std.standard.integer range
-- CHECK-NEXT: 735..736 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 740..741 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 756..772 c.add(c.get + 1) : procedure via work.p.counter.add
-- CHECK-NEXT: 756..757 c : work.p.counter
-- CHECK-NEXT: 762..771 c.get + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 762..767 c.get : std.standard.integer via work.p.counter.get[1]
-- CHECK-NEXT: 762..763 c : work.p.counter
-- CHECK-NEXT: 770..771 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 778..779 r : std.standard.real
-- CHECK-NEXT: 783..791 c.get(2) : std.standard.real via work.p.counter.get[2]
-- CHECK-NEXT: 783..784 c : work.p.counter
-- CHECK-NEXT: 789..790 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 797..798 n : std.standard.integer
-- CHECK-NEXT: 802..818 b'length + c.get : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 802..810 b'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NEXT: 802..803 b : std.standard.bit_vector
-- CHECK-NEXT: 813..818 c.get : std.standard.integer via work.p.counter.get[1]
-- CHECK-NEXT: 813..814 c : work.p.counter
-- CHECK-NEXT: 829..834 c.get : std.standard.integer via work.p.counter.get[1]
-- CHECK-NEXT: 829..830 c : work.p.counter
-- CHECK-NEXT: 892..902 0 to c.get : std.standard.integer range
-- CHECK-NEXT: 892..893 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 897..902 c.get : std.standard.integer via work.p.counter.get[1]
-- CHECK-NEXT: 897..898 c : work.p.counter
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 270..271 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 324..325 v : std.standard.integer
-- CHECK-NEXT: 329..334 v + n : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 329..330 v : std.standard.integer
-- CHECK-NEXT: 333..334 n : std.standard.integer
-- CHECK-NEXT: 410..411 v : std.standard.integer
-- CHECK-NEXT: 502..517 real(v * scale) : std.standard.real conversion
-- CHECK-NEXT: 507..516 v * scale : std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 507..508 v : std.standard.integer
-- CHECK-NEXT: 511..516 scale : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type counter is protected
    procedure add (n : integer);
    impure function get return integer;
    impure function get (scale : integer) return real;
  end protected;
end;
package body p is
  type counter is protected body
    variable v : integer := 0;
    procedure add (n : integer) is
    begin
      v := v + n;
    end;
    impure function get return integer is
    begin
      return v;
    end;
    impure function get (scale : integer) return real is
    begin
      return real(v * scale);
    end;
  end protected body;
end;
use work.p.all;
entity e is
end;
architecture a of e is
  shared variable c : counter;
begin
  process
    variable n : integer;
    variable r : real;
    variable b : bit_vector(0 to 7);
  begin
    c.add(c.get + 1);
    r := c.get(2);
    n := b'length + c.get;
    case c.get is
      when others => null;
    end case;
    for i in 0 to c.get loop
    end loop;
    wait;
  end process;
end;
