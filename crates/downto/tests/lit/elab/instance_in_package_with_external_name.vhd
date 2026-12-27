-- The instances declared in an instance of a package are elaborated with it
-- (LRM 14.4.2.9), and the instance itself, declared beside its package, is not
-- one of them. Elaboration follows the declarations of a library package that
-- has an external name, here in its body (LRM 8.7), one by one, and an instance
-- there whose actual waits for a generic of the package around it took its own
-- elaboration for a part of it, without end.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT: signal hidden : integer
-- CHECK-NEXT: constant k : integer = 23
-- CHECK-NEXT: constant l : integer = 24
-- CHECK-NOT: DT0
-- FILE: t.vhd
package outer is
  generic (n : integer);
  package mid is
    generic (d : integer);
    package low is
      generic (e : integer);
      constant c : integer := d + e;
    end package;
    package held is new low generic map (e => 1);
    constant c : integer := d;
  end package;
  package m is new mid generic map (d => 20 + n);
end package;
package body outer is
  procedure check is
  begin
    assert <<signal .top.hidden : integer>> = 1;
  end procedure;
end package body;
package outer_3 is new work.outer generic map (n => 3);
entity top is
end entity;
architecture rtl of top is
  signal hidden : integer := 1;
  constant k : integer := work.outer_3.m.c;
  constant l : integer := work.outer_3.m.held.c;
begin
end architecture;
