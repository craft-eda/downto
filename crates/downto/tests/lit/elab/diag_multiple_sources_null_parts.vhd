-- A null slice names no scalar: as a target it adds no driver and no
-- `drives` line, and as an actual or a formal of a port map no source
-- (LRM 8.5, 14.7.2, 6.4.2.3); a sensitivity list still names it (LRM
-- 11.3). So do signals whose elements are null arrays. Parts of a signal
-- of more than 2 ** 61 scalars are numbered and named without overflow;
-- only the scalar two processes share is reported.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit_vector(9 downto 0)
-- CHECK-NEXT:   signal t : bit_vector(0 to 9)
-- CHECK-NEXT:   signal e : empties
-- CHECK-NEXT:   signal n : bit_vector(0 to -1)
-- CHECK-NEXT:   signal h : huge
-- CHECK-NEXT:   signal w : bit_vector(3 downto 0)
-- CHECK-NEXT:   u1: work.nul(a)
-- CHECK-NEXT:     port q : out bit_vector(0 to -1)
-- CHECK-NEXT:     port r : out bit_vector(3 downto 0)
-- CHECK-NEXT:   u2: work.nul(a)
-- CHECK-NEXT:     port q : out bit_vector(0 to -1)
-- CHECK-NEXT:     port r : out bit_vector(3 downto 0)
-- CHECK-NEXT:   u3: work.nul(a)
-- CHECK-NEXT:     port q : out bit_vector(0 to -1)
-- CHECK-NEXT:     port r : out bit_vector(3 downto 0)
-- CHECK-NEXT:   u4: work.nul(a)
-- CHECK-NEXT:     port q : out bit_vector(0 to -1)
-- CHECK-NEXT:     port r : out bit_vector(3 downto 0)
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     sensitivity s(5 downto 6), t(3 to 2)
-- CHECK-NEXT:   _p1: assignment
-- CHECK-NEXT:   _p2: assignment
-- CHECK-NEXT:   _p3: assignment
-- CHECK-NEXT:   _p4: assignment
-- CHECK-NEXT:     drives h(1073741823)(2)(1073741823)
-- CHECK-NEXT:   _p5: assignment
-- CHECK-NEXT:     drives h(1073741823)(2)(1073741822)
-- CHECK-NEXT:   _p6: assignment
-- CHECK-NEXT:     drives h(1073741823)(2)(1073741823)
-- CHECK-NEXT: t.vhd:504..508: error[DT0458]: signal h(1073741823)(2)(1073741823) is not resolved and has 2 sources: process _p4 and process _p6 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:883..921: note: a source
-- CHECK-NEXT: t.vhd:965..1003: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity nul is
  port (q : out bit_vector(0 to -1); r : out bit_vector(3 downto 0));
end entity;
architecture a of nul is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  type empties is array (0 to 3) of bit_vector(0 to -1);
  type big is array (0 to 2) of bit_vector(0 to 2 ** 30 - 1);
  type huge is array (0 to 2 ** 30 - 1) of big;
  signal s : bit_vector(9 downto 0);
  signal t : bit_vector(0 to 9);
  signal e : empties;
  signal n : bit_vector(0 to -1);
  signal h : huge;
  signal w : bit_vector(3 downto 0);
begin
  p : process (s(5 downto 6), t(3 to 2)) is
  begin
    s(5 downto 6) <= (others => '0');
    t(3 to 2) <= (others => '0');
    s(0 downto 1) <= (others => '0');
    e <= (others => (others => '0'));
    n <= (others => '0');
  end process;
  s(5 downto 6) <= (others => '1');
  e(1) <= (others => '1');
  n <= (others => '1');
  h(2 ** 30 - 1)(2)(2 ** 30 - 1) <= '1';
  h(2 ** 30 - 1)(2)(2 ** 30 - 2) <= '0';
  h(2 ** 30 - 1)(2)(2 ** 30 - 1) <= '0';
  u1 : entity work.nul port map (q => s(5 downto 6), r => w);
  u2 : entity work.nul port map (q => n, r => open);
  u3 : entity work.nul port map (q(0 to -1) => t(3 to 2), r => open);
  u4 : entity work.nul port map (q => e(2), r => open);
end architecture;
