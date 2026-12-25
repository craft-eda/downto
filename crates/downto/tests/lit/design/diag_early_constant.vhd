-- A deferred constant that is read before it has its value is unknown
-- because of the error at that read, not only because of the warning there:
-- read in its own package (a), in a function its full declaration calls (b),
-- or by the constant it needs itself, in a package instance (c). The error of
-- bad, which h names in a statement no call reaches, is nearer to b and
-- explains nothing (DS-12, LRM 4.8).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of port a: error, DT0222 at t.vhd:{{[0-9.]+}}: deferred constant first is named before
-- CHECK-NEXT: unknown 1: the subtype of port b: error, DT0222 at t.vhd:{{[0-9.]+}}: deferred constant called is named before
-- CHECK-NEXT: unknown 2: the subtype of port c: error, DT0222 at t.vhd:{{[0-9.]+}}: deferred constant second is named before
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package p is
  constant first : natural;
  constant k : natural := first + 1;
end package;
package body p is
  constant first : natural := 3;
end package body;
package r is
  constant bad : bit := 5;
  function h (n : natural) return natural;
end package;
package body r is
  function h (n : natural) return natural is
  begin
    if n = 9 then
      return bit'pos(bad);
    end if;
    return n;
  end function;
end package body;
package g is
  generic (w : natural);
  constant called : natural;
end package;
package body g is
  function f3 return natural is
  begin
    return called;
  end function;
  function f2 return natural is
  begin
    return f3;
  end function;
  function f1 return natural is
  begin
    return f2;
  end function;
  constant called : natural := w + work.r.h(1) + f1;
end package body;
package i is new work.g generic map (w => 1);
package m is
  generic (w : natural);
  constant one : natural;
  constant second : natural;
end package;
package body m is
  constant one : natural := w + second;
  constant second : natural := w + one;
end package body;
package j is new work.m generic map (w => 1);
entity top is
  port (
    a : in bit_vector(work.p.k downto 0);
    b : in bit_vector(work.i.called downto 0);
    c : in bit_vector(work.j.one downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
