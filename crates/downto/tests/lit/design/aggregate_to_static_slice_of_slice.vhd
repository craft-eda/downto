-- The subtype of a target that is a slice with static bounds has its index range,
-- also where it is one of a slice with bounds that are not static. An aggregate
-- has its own from there, and any other value is converted to it (DS-9, LRM 8.5,
-- 9.3.3.3, 10.6.2.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 6
-- CHECK: type 6: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 7: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range 3 downto 2) of type 1
-- CHECK-NEXT: type 10: work.top(rtl).words array (type 0 range <>) of type 4
-- CHECK-NEXT: type 11: work.top(rtl).words array (type 0 range 1 downto 1) of type 4
-- CHECK-NEXT: port d : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port a : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port b : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port n : in type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal w : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: process on n, a, b, d(1 downto 0) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: variable v : type 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: v((n + 3) downto n)(3 downto 2) := (3 => a, 2 => b) : type 9
-- CHECK-NEXT: v((n + 3) downto n)(3 downto 2) := (others => a) : type 9
-- CHECK-NEXT: v((n + 3) downto n)(3 downto 2) := d(1 downto 0) as type 9
-- CHECK-NEXT: v((n + 5) downto n)((n + 3) downto n)(3 downto 2) := (3 => a, 2 => b) : type 9
-- CHECK-NEXT: w(n)((n + 1) downto n)(1 downto 0) <= (1 => a, 0 => b) : type 6
-- CHECK-NEXT: w((n + 1) downto n)(1 downto 1) <= (1 => (3 => a, others => b)) : type 11
-- CHECK-NEXT: x <= v
-- CHECK-NEXT: not yet emitted: attributes (DS-5)
-- FILE: t.vhd
entity top is
  port (d : in bit_vector(7 downto 0); a, b : in bit; n : in natural range 0 to 2; x : out bit_vector(7 downto 0));
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector;
  signal w : words(3 downto 0)(3 downto 0);
begin
  process (all)
    variable v : bit_vector(7 downto 0);
    alias l : bit_vector(7 downto 0) is v;
  begin
    v(n + 3 downto n)(3 downto 2) := (3 => a, 2 => b);
    l(n + 3 downto n)(3 downto 2) := (others => a);
    v(n + 3 downto n)(3 downto 2) := d(1 downto 0);
    v(n + 5 downto n)(n + 3 downto n)(3 downto 2) := (3 => a, 2 => b);
    w(n)(n + 1 downto n)(1 downto 0) <= (1 => a, 0 => b);
    w(n + 1 downto n)(1 downto 1) <= (1 => (3 => a, others => b));
    x <= v;
  end process;
end architecture;
