-- A declaration of several names is a sequence of single-name declarations
-- (LRM 6.4.2.1): each name has consecutive ordinals and its position in the
-- list, and all copies share one subtype indication and initial value.
-- Name resolution resolves copy k at the ordinal of name k, so `b` in the
-- process below is an error for the copy declaring b, not the outer b.
-- RUN: downto hir --bodies e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 0 ports
-- CHECK-NEXT: 0 signal x in : (subtype bit) [mark bit] [name 1 of 2]
-- CHECK-NEXT: 1 signal y in : (subtype bit) [mark bit] [name 2 of 2]
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(arch) architecture e.vhd
-- CHECK-NEXT: 0 constant b : (subtype integer) := 1
-- CHECK-NEXT: 1 signal s : (subtype bit)
-- CHECK-NEXT: 2 signal t : (subtype bit) [name 1 of 3]
-- CHECK-NEXT: 3 signal u : (subtype bit) [name 2 of 3]
-- CHECK-NEXT: 4 signal v : (subtype bit) [name 3 of 3]
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: process
-- CHECK-NEXT: body process
-- CHECK-NEXT: 0 variable a : (subtype integer) := b [name 1 of 2]
-- CHECK-NEXT: 1 variable b : (subtype integer) := b [name 2 of 2]
-- CHECK-NEXT: 2 variable c : (subtype integer) := c [name 1 of 2]
-- CHECK-NEXT: 3 variable d : (subtype integer) := c [name 2 of 2]
-- CHECK-NEXT: wait
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
  port (x, y : in bit);
end;
architecture arch of e is
  constant b : integer := 1;
  signal s : bit;
  signal t, u, v : bit;
begin
  process
    variable a, b : integer := b;
    variable c, d : integer := c;
  begin
    wait;
  end process;
end;
