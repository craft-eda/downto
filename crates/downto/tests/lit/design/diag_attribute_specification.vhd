-- A name that reads a user-defined attribute is not evaluated, whether or not
-- the attribute specification has an error, so the error is no reason for what
-- reads the attribute (DS-12, LRM 7.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of constant from_clk: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant from_clk is not evaluated (attribute) (in work.top(a))
-- CHECK-NEXT: unknown 1: the value of constant from_rst: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant from_rst is not evaluated (attribute) (in work.top(a))
-- CHECK-NEXT: unknown 2: the value of constant next_one: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant next_one is not evaluated (attribute) (in work.top(a))
-- CHECK-NEXT: unknown 3: the value of attribute twice: error, DT0213 at t.vhd:{{[0-9.]+}}: base is used before its declaration
-- CHECK-NEXT: signal clk : type 0, unresolved at
-- CHECK-NEXT: signal rst : type 0, unresolved at
-- CHECK-NEXT: constant from_clk : type 1 = unknown 0 at
-- CHECK-NEXT: constant from_rst : type 1 = unknown 1 at
-- CHECK-NEXT: constant next_one : type 1 = unknown 2 at
-- CHECK-NEXT: constant base : type 1 = 4 at
-- FILE: t.vhd
entity top is
end entity;

architecture a of top is
  attribute twice : integer;
  signal clk, rst : bit;
  attribute twice of clk : signal is base * 2;
  attribute twice of rst : signal is 8;
  constant from_clk : integer := clk'twice;
  constant from_rst : integer := rst'twice;
  constant next_one : integer := from_clk + 1;
  constant base : integer := 4;
begin
end architecture;
