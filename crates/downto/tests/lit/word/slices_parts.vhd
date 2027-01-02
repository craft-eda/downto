-- A slice with bounds that are not static at the end of a longer name, behind an
-- alias and behind the parameter of a procedure, and the aggregates that take
-- their index range from it (WS-8; LRM 8.5, 9.3.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process memory in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: register w : type 6, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': hold with (m)((expr 5 + 1) downto expr 5) => d(1 downto 0)
-- CHECK-NEXT: initial: ((0, 0, 0, 0, 0, 0, 0, 0) (7 downto 0), (0, 0, 0, 0, 0, 0, 0, 0) (7 downto 0), (0, 0, 0, 0, 0, 0, 0, 0) (7 downto 0), (0, 0, 0, 0, 0, 0, 0, 0) (7 downto 0)) (0 to 3), default
-- CHECK-NEXT: process field in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: register p.g : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': hold with ((n + 3) downto n) => d
-- CHECK-NEXT: initial: (0, 0, 0, 0, 0, 0, 0, 0) (7 downto 0), default
-- CHECK-NEXT: process inner in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: register o : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': hold with (expr 27 downto n)((n + 2) downto (n + 1)) => d(1 downto 0) with (expr 27 downto n)(m) => a
-- CHECK-NEXT: initial: (0, 0, 0, 0, 0, 0, 0, 0) (7 downto 0), default
-- CHECK-NEXT: process behind in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: register r : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising clk from '0' to '1': hold with ((n + 3) downto n) => d with ((expr 44 + 1) downto expr 44) => d(3 downto 2) as type 11
-- CHECK-NEXT: initial: (0, 0, 0, 0, 0, 0, 0, 0) (7 downto 0), default
-- CHECK-NEXT: process aggregates in block 0 at t.vhd:{{[0-9.]+}}: items 4, 5, 6
-- CHECK-NEXT: item 4: assign x0 : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "00000000" (7 downto 0) with (expr 54 downto n) => (0 => a, 1 => b)
-- CHECK-NEXT: item 5: assign x1 : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "00000000" (7 downto 0) with ((n + 3) downto n) => (others => a) with (expr 54 downto n) => (a, b) as type 11
-- CHECK-NEXT: item 6: assign y : type 5, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "00000000" (0 to 7) with (n to expr 54) => (0 => a, 1 => b) as type 14
-- CHECK-NEXT: process unrolled in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign z : type 4, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "00000000" (7 downto 0) with ((expr 75 + 1) downto expr 75) => (1 downto 0 => expr 71) with ((expr 79 + 1) downto expr 79) => (2 downto 1 => expr 71) as type 11
-- CHECK-NEXT: sources of x0: item 4; unresolved
-- CHECK-NEXT: sources of x1: item 5; unresolved
-- CHECK-NEXT: sources of y: item 6; unresolved
-- CHECK-NEXT: sources of z: item 7; unresolved
-- CHECK-NEXT: sources of w: item 0; unresolved
-- CHECK-NEXT: sources of p: item 1; unresolved
-- CHECK-NEXT: sources of o: item 2; unresolved
-- CHECK-NEXT: sources of r: item 3; unresolved
-- FILE: t.vhd
entity top is
  port (clk, a, b : in bit; n, m : in natural range 0 to 3; d : in bit_vector(3 downto 0);
        x0, x1 : out bit_vector(7 downto 0); y : out bit_vector(0 to 7); z : out bit_vector(7 downto 0));
end entity;
architecture rtl of top is
  type words is array (0 to 3) of bit_vector(7 downto 0);
  type pair is record f : bit; g : bit_vector(7 downto 0); end record;
  signal w : words;
  signal p : pair;
  signal o, r : bit_vector(7 downto 0);
  alias l : bit_vector(7 downto 0) is r;
  procedure put(signal s : out bit_vector; k : in natural; v : in bit_vector(1 downto 0)) is
  begin
    s(2 * k + 1 downto 2 * k) <= v;
  end procedure;
begin
  memory : process (clk)
  begin
    if rising_edge(clk) then
      w(m)(2 * n + 1 downto 2 * n) <= d(1 downto 0);
    end if;
  end process;
  field : process (clk)
  begin
    if rising_edge(clk) then
      p.g(n + 3 downto n) <= d;
    end if;
  end process;
  -- The bounds of the inner slice are index values of the outer one.
  inner : process (clk)
  begin
    if rising_edge(clk) then
      o(n + 3 downto n)(n + 2 downto n + 1) <= d(1 downto 0);
      o(n + 3 downto n)(m) <= a;
    end if;
  end process;
  behind : process (clk)
  begin
    if rising_edge(clk) then
      l(n + 3 downto n) <= d;
      put(r, m, d(3 downto 2));
    end if;
  end process;
  -- The first choice is the left element for a target with `to` and the right one
  -- for a target with `downto`.
  aggregates : process (all)
  begin
    x0 <= (others => '0');
    x0(n + 1 downto n) <= (0 => a, 1 => b);
    x1 <= (others => '0');
    x1(n + 3 downto n) <= (others => a);
    x1(n + 1 downto n) <= (a, b);
    y <= (others => '0');
    y(n to n + 1) <= (0 => a, 1 => b);
  end process;
  -- The choice gets its value from a loop.
  unrolled : process (all)
  begin
    z <= (others => '0');
    for k in 0 to 1 loop
      z(3 * k + n + 1 downto 3 * k + n) <= (k + 1 downto k => d(1 downto 0));
    end loop;
  end process;
end architecture;
