-- What the stage does not give of access types is unknown, and the type is
-- there: an allocator (LRM 9.3.7), and what a type designates where its
-- constraint depends on a variable of the process or calls a function (LRM
-- 5.4.1, DS-12). Two such constraints are not taken for one.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(sim)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: bit_vector = std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 3: ptr = work.top(sim).ptr access type 2
-- CHECK-NEXT: type 4: work.top(sim).ptr access unknown 1
-- CHECK-NEXT: type 5: called = work.top(sim).ptr access unknown 2
-- CHECK-NEXT: type 6: work.top(sim).ptr access unknown 4
-- CHECK-NEXT: type 7: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the initial value of variable a: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the initial value of variable a reads or makes an access value, which is not lowered (in work.top(sim))
-- CHECK-NEXT: unknown 1: what variable b designates: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what variable b designates is not evaluated (object) (in work.top(sim))
-- CHECK-NEXT: unknown 2: what variable c designates: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what variable c designates is not evaluated (unsupported) (in work.top(sim))
-- CHECK-NEXT: unknown 3: the subtype of variable d: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of variable d is not evaluated (attribute) (in work.top(sim))
-- CHECK-NEXT: unknown 4: what variable e designates: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what variable e designates is not evaluated (object) (in work.top(sim))
-- CHECK-NEXT: unknown 5: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned reads or makes an access value, which is not lowered (in work.top(sim))
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable n : type 0 at
-- CHECK-NEXT: variable a : type 3 = unknown 0 at
-- CHECK-NEXT: variable b : type 4 at
-- CHECK-NEXT: variable c : type 5 at
-- CHECK-NEXT: variable d : unknown 3 at
-- CHECK-NEXT: variable e : type 6 at
-- CHECK-NEXT: a := unknown 5
-- CHECK-NEXT: unknown 1 := '1'
-- CHECK-NEXT: c := null
-- CHECK-NEXT: wait
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the initial value of variable a reads or makes an access value, which is not lowered (in work.top(sim))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what variable b designates is not evaluated (object) (in work.top(sim))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what variable c designates is not evaluated (unsupported) (in work.top(sim))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of variable d is not evaluated (attribute) (in work.top(sim))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what variable e designates is not evaluated (object) (in work.top(sim))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned reads or makes an access value, which is not lowered (in work.top(sim))
-- FILE: t.vhd
entity top is
end entity;
architecture sim of top is
  type ptr is access bit_vector;
  function above(n : natural) return natural is
  begin
    return n + 1;
  end function;
  subtype called is ptr(above(2) downto 0);
begin
  process
    variable n : natural;
    variable a : ptr := new bit_vector(1 to 3);
    variable b : ptr(n downto 0);
    variable c : called;
    variable d : b.all'subtype;
    variable e : ptr(n downto 1);
  begin
    a := new bit_vector'("01");
    b(0) := '1';
    c := null;
    wait;
  end process;
end architecture;
