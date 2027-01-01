-- The context gives a named aggregate its direction also where it is the value for
-- a slice with bounds that are not static: that of the slice, here `downto` for x
-- and `to` for y, which its elements are then matched with from the left (DS-9, LRM
-- 9.3.3.3). Parentheses change nothing.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT: unit 0: work.top(rtl)
-- CHECK-NEXT: entity t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: architecture t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: type 0: std.standard.integer range 0 to 2
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 2 range 3 downto 0) of type 1
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 2 range 0 to 3) of type 1
-- CHECK-NEXT: type 5: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 2 range <>) of type 1
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 2 range 1 downto 0) of type 1
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 2 range 0 to 1) of type 1
-- CHECK-NEXT: type 9: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port n : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port a : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port b : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 4, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: process on n, a, b at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: variable v : type 3 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: x((n + 1) downto n) <= (0 => a, 1 => b) : type 7
-- CHECK-NEXT: y(n to (n + 1)) <= (0 => a, 1 => b) : type 8
-- CHECK-NEXT: v((n + 1) downto n) := (1 => a, 0 => b) : type 7
-- CHECK-NEXT: x((n + 1) downto n) <= (1 => '1', 0 => '0') : type 7
-- CHECK-NEXT: x((n + 1) downto n) <= (1 => '1', 0 => '0') : type 7
-- CHECK-NEXT: for k : type 5 in 0 to 1 loop at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: x(((2 * k) + 1) downto (2 * k)) <= (1 => a, 0 => b) : type 7
-- CHECK-NEXT: not yet emitted: attributes (DS-5)
-- FILE: t.vhd
entity top is
  port (n : in natural range 0 to 2; a, b : in bit; x : out bit_vector(3 downto 0); y : out bit_vector(0 to 3));
end entity;
architecture rtl of top is
begin
  process (all)
    variable v : bit_vector(3 downto 0);
  begin
    x(n + 1 downto n) <= (0 => a, 1 => b);
    y(n to n + 1) <= (0 => a, 1 => b);
    v(n + 1 downto n) := ((1 => a, 0 => b));
    x(n + 1 downto n) <= (1 => '1', 0 => '0');
    x(n + 1 downto n) <= ((1 => '1', 0 => '0'));
    for k in 0 to 1 loop
      x(2 * k + 1 downto 2 * k) <= (1 => a, 0 => b);
    end loop;
  end process;
end architecture;
