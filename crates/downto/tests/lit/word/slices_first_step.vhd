-- The first step of an update can be a slice with bounds that are not static, where
-- an index follows it: the index is an index value of the prefix and not an offset
-- into the slice, and it is an error if the slice does not have it (LRM 8.4, 8.5;
-- WS-13). A slice with bounds of an enumeration type has them as values of it.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign q : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "00000000" (7 downto 0) with ((n + 3) downto n)(m) => a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign first : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): load, else idle
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign f : type 6, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "0000" (idle to stop) with (first to type 5'succ(first)) => (a, d(0)) as type 15
-- CHECK-NEXT: sources of q: item 0; unresolved
-- CHECK-NEXT: sources of first: item 1; unresolved
-- CHECK-NEXT: sources of f: item 2; unresolved
-- FILE: t.vhd
entity top is
  port (a : in bit; n, m : in natural range 0 to 7; d : in bit_vector(1 downto 0);
        q : out bit_vector(7 downto 0));
end entity;
architecture rtl of top is
  type state is (idle, load, run, stop);
  type flags is array (state) of bit;
  signal first : state;
  signal f : flags;
begin
  process (all)
  begin
    q <= (others => '0');
    q(n + 3 downto n)(m) <= a;
  end process;
  first <= load when a = '1' else idle;
  process (all)
  begin
    f <= (others => '0');
    f(first to state'succ(first)) <= (a, d(0));
  end process;
end architecture;
