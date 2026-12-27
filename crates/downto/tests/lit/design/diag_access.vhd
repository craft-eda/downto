-- An object that can have no access type (LRM 4.2.2.1, 5.4.1, 6.4.2.3), an
-- alias of a part of a designated object (LRM 6.6.2, 8.1) and a constraint with
-- an error are unknown, and each cites the error that is its cause (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(sim)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: bit_vector = std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 3: ptr = work.top(sim).ptr access type 2
-- CHECK-NEXT: type 4: work.top(sim).ptr access unknown 1
-- CHECK-NEXT: type 5: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the subtype of signal s: error, DT0311 at t.vhd:{{[0-9.]+}}: a signal cannot be of access type ptr
-- CHECK-NEXT: unknown 1: what variable b designates: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: unknown 2: the target: error, DT0333 at t.vhd:{{[0-9.]+}}: the name of an object alias must be a static name, and this one names part of the object an access value designates, as its prefix is of an access type (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: signal s : unknown 0, resolution unknown 0 at
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable a : type 3 at
-- CHECK-NEXT: variable b : type 4 at
-- CHECK-NEXT: unknown 2 := '1'
-- CHECK-NEXT: unknown 1 := '1'
-- CHECK-NEXT: a.all := b.all
-- CHECK-NEXT: wait
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0311]: a signal cannot be of access type ptr
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0333]: the name of an object alias must be a static name, and this one names part of the object an access value designates, as its prefix is of an access type (LRM 6.6.2 c, 8.1)
-- FILE: t.vhd
entity top is
end entity;
architecture sim of top is
  type ptr is access bit_vector;
  signal s : ptr;
begin
  process
    variable a : ptr;
    variable b : ptr(missing downto 0);
    alias part : bit is a(1);
  begin
    part := '1';
    b(0) := '1';
    a.all := b.all;
    wait;
  end process;
end architecture;
