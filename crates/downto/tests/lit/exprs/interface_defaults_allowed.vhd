-- Generics, ports of mode in, out, inout and buffer, constant parameters
-- and variable parameters of mode in can have a default expression, and a
-- linkage port without one is legal (LRM 6.5.2).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 38..39 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 64..67 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 84..87 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 106..109 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 129..132 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 206..207 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 233..234 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 251..252 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 302..303 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 342..343 x : std.standard.integer
-- CHECK-NEXT: 410..413 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (g : integer := 1);
  port (i : in bit := '0'; o : out bit := '1'; b : inout bit := '0'; f : buffer bit := '0');
end;
architecture a of e is
  procedure p1 (variable v : in integer := 0; constant c : integer := 1; n : integer := 2) is
  begin
  end;
  function f1 (x : integer := 3) return integer is
  begin
    return x;
  end;
  component c is
    port (l : linkage bit; s : in bit := '1');
  end component;
begin
end;
