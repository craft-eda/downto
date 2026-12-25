-- The declarations of library packages that read a deferred constant have
-- its value during elaboration (LRM 4.8, 14.2): those of its own body, as
-- m = 4 and s = 5, those a function reads, as f = 3 + 4 = 7, and those of
-- another package, as d = 3 + 1 = 4 and e = 5 + 2 = 7.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   signal s1 : bit_vector(0 to 5)
-- CHECK-NEXT:   signal s2 : bit_vector(0 to 7)
-- CHECK-NEXT:   signal s3 : bit_vector(0 to 4)
-- CHECK-NEXT:   signal s4 : bit_vector(0 to 7)
-- CHECK-NEXT:   signal s5 : bit_vector(1 to 5)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant k : natural;
  constant s : natural;
  function f return natural;
end package;
package body p is
  constant k : natural := 3;
  constant m : natural := k + 1;
  constant s : natural := m + 1;
  function f return natural is
  begin
    return k + m;
  end function;
end package body;
package q is
  constant d : natural := work.p.k + 1;
  constant e : natural;
  subtype st is bit_vector(1 to work.p.s);
end package;
package body q is
  constant e : natural := work.p.s + 2;
end package body;
entity top is
end entity;
architecture a of top is
  signal s1 : bit_vector(0 to work.p.s);
  signal s2 : bit_vector(0 to work.p.f);
  signal s3 : bit_vector(0 to work.q.d);
  signal s4 : bit_vector(0 to work.q.e);
  signal s5 : bit_vector(work.q.st'range);
begin
end architecture;
