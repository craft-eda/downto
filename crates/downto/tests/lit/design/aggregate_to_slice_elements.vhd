-- The aggregates in an aggregate for a slice whose bounds are not static have the
-- subtype of the elements of the slice: `1 => a, 0 => b` gives a to the left
-- element of a word of `1 downto 0`. A slice with the range of an array has no
-- written direction, so a named aggregate for it has an open index range (DS-9,
-- LRM 8.5, 9.3.3.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 6
-- CHECK: type 4: std.standard.bit_vector array (type 2 range 1 downto 0) of type 1
-- CHECK-NEXT: type 5: work.top(rtl).words array (type 2 range 3 downto 0) of type 4
-- CHECK-NEXT: type 6: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 7: work.top(rtl).words array (type 2 range <>) of type 4
-- CHECK-NEXT: type 8: work.top(rtl).words array (type 2 range 0 to 1) of type 4
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 2 range <>) of type 1
-- CHECK-NEXT: type 10: bit_vector = std.standard.bit_vector array (type 2 range <>) of type 1
-- CHECK-NEXT: port n : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port a : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port b : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal w : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: process on n, a, b, x at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: w((n + 1) downto n) <= (others => (1 => a, 0 => b)) : type 7
-- CHECK-NEXT: w((n + 1) downto n) <= (others => "10" (1 downto 0)) : type 7
-- CHECK-NEXT: w((n + 1) downto n) <= ((others => a), (0 => b, others => a)) : type 8
-- CHECK-NEXT: w((n + 1) downto n)(n) <= (others => a) : type 4
-- CHECK-NEXT: for k : type 6 in 0 to 1 loop at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: call subprogram 0(x, x(((2 * k) + 1) downto (2 * k)), a, b)
-- CHECK-NEXT: subprogram 0: procedure work.top(rtl).set[std.standard.bit_vector, std.standard.bit_vector, std.standard.bit, std.standard.bit] in block 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter s : signal out type 3 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter l : constant in type 10 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter a : constant in type 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter b : constant in type 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: s(l'range(1)) <= (1 => a, 0 => b) : type 9
-- CHECK-NEXT: s(l'range(1)) <= (others => a) : type 9
-- CHECK-NEXT: not yet emitted: attributes (DS-5)
-- FILE: t.vhd
entity top is
  port (n : in natural range 0 to 2; a, b : in bit; x : out bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector;
  signal w : words(3 downto 0)(1 downto 0);
  procedure set(signal s : out bit_vector; l : bit_vector; a, b : bit) is
  begin
    s(l'range) <= (1 => a, 0 => b);
    s(l'range) <= (others => a);
  end procedure;
begin
  process (all)
  begin
    w(n + 1 downto n) <= (others => (1 => a, 0 => b));
    w(n + 1 downto n) <= (others => (1 => '1', 0 => '0'));
    w(n + 1 downto n) <= ((others => a), (0 => b, others => a));
    w(n + 1 downto n)(n) <= (others => a);
    for k in 0 to 1 loop
      set(x, x(2 * k + 1 downto 2 * k), a, b);
    end loop;
  end process;
end architecture;
