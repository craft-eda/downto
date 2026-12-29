-- The predefined resolution is never looked at element by element, so the size of a
-- signal does not matter for it. An element without a resolution is still found if
-- two processes have it (WS-10, LRM 6.4.2.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of m: item 0; elements elements resolved
-- CHECK-NEXT: sources of n: item 1, item 2; elements elements resolved
-- CHECK-NEXT: sources of w: item 3, item 4, item 5, item 6; elements fields (unresolved, elements resolved)
-- CHECK-NEXT: sources of work.p.both: item 7, item 8; refused
-- CHECK-NEXT: sources of work.p.apart: item 9, item 10, item 11; elements fields (unresolved, elements resolved)
-- CHECK-NEXT: signal work.p.both: refused (resolution) at t.vhd:{{[0-9.]+}}: it has several sources and no resolution function, which is an error (LRM 6.4.2.3)
-- FILE: t.vhd
library ieee; use ieee.std_logic_1164.all;
package p is
  type ram is array (natural range <>) of std_logic_vector(31 downto 0);
  type word is record valid : std_ulogic; data : std_logic_vector(31 downto 0); end record;
  type words is array (0 to 1048575) of word;
  signal both, apart : words;
end package;
library ieee; use ieee.std_logic_1164.all;
use work.p.all;
entity top is
  port (clk : in std_logic; a : in integer range 0 to 7; d, e : in std_logic_vector(31 downto 0));
end entity;
architecture rtl of top is
  signal m : ram(0 to 7);
  signal n : ram(0 to 1048575);
  signal w, v : words;
begin
  process (clk) begin
    if rising_edge(clk) then m(a) <= d; end if;
  end process;
  n(3) <= d;
  n(3)(31 downto 16) <= e(31 downto 16);
  w(5).data <= d;
  w(5).data <= e;
  w(5).valid <= clk;
  w(6 to 7) <= w(8 to 9);
  both(5 to 7) <= v(8 to 10);
  both(6).valid <= clk;
  apart(5 to 7) <= v(8 to 10);
  apart(6).data <= d;
  apart(4).valid <= clk;
end architecture;
