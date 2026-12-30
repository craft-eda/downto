-- A signal in an expression is not in the net of the port: the anonymous signal
-- stands between them (WS-2, WS-7, WS-13, LRM 6.5.6.3, 14.7.3.1).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 2: work.top(a)
-- What reads the activity of the port does not read that of `s`, so `p1` has
-- items and those of `p2` stand after them. The signal `t` is the actual itself.
-- CHECK: process p1 in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: process p2 in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign r : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not e)
-- CHECK-NEXT: process p3 in block 0 at t.vhd:{{[0-9.]+}}: refused (activity)
-- An item drives `y`, which the port `v` connects with `c1`, and `x`, which it
-- does not connect with `c`.
-- CHECK: item 2: register x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': d
-- CHECK: item 3: register y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c1 from '0' to '1' driven by an item: d
-- CHECK: signal <u.i> in block 0 for instance 0 connection 0 at t.vhd:{{[0-9.]+}}: refused (activity)
-- CHECK: sources of s: item 0; unresolved
-- CHECK-NEXT: sources of t: process 2; unresolved
-- FILE: t.vhd
entity l is
  port (i : in bit; o : out bit);
end entity;
architecture a of l is
begin
  process (i'transaction) begin o <= i'transaction; end process;
end architecture;
entity m is
  port (v : in bit_vector(1 downto 0));
end entity;
architecture a of m is
begin
end architecture;
entity top is
  port (c, c1, d, e : in bit; q, r, z : out bit);
end entity;
architecture a of top is
  signal s, t, x, y : bit;
begin
  p1 : process (d) begin s <= d; end process;
  p2 : process (e) begin r <= not e; end process;
  p3 : process (d) begin t <= d; end process;
  process (c) begin if rising_edge(c) then x <= d; end if; end process;
  process (c1) begin if rising_edge(c1) then y <= d; end if; end process;
  u : entity work.l port map (i => not s, o => q);
  w : entity work.l port map (i => t, o => z);
  k : entity work.m port map (v(1) => x, v(0) => not c);
  k1 : entity work.m port map (v(1) => y, v(0) => c1);
end architecture;
