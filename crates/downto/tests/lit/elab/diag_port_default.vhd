-- The default of a port of mode in that is unassociated or open gives its
-- effective and driving value (LRM 14.3.5), which must belong to its
-- subtype (14.7.3.4): DT0401 or DT0400 at the default (bad_open). The
-- default of a connected port of mode in, also through inertial, is not
-- evaluated at elaboration, and neither is that of a port of another mode,
-- which only gives the initial contents of its drivers (6.5.2); so the ok_
-- instances report nothing, although some of their defaults lie outside
-- the port's subtype.
-- Instances that share an unresolved actual through ports of mode out,
-- inout, buffer or linkage are its sources, which DT0458 reports (6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s3 : bit_vector(2 downto 0)
-- CHECK-NEXT:   signal s4 : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal n : integer range 0 to 3
-- CHECK-NEXT:   signal n7 : integer range 0 to 7
-- CHECK-NEXT:   ok_expr: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   ok_open: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   ok_signal: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   ok_inertial: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   ok_out: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 5
-- CHECK-NEXT:     port d : in bit_vector(4 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   ok_idiom: work.wide(a)
-- CHECK-NEXT:     port v : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   ok_out_open: work.wide(a)
-- CHECK-NEXT:     port v : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   bad_open: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT: t.vhd:96..102: error[DT0401]: value of length 4 does not match the length 3 of bit_vector (in instance :top:bad_open)
-- CHECK-NEXT: t.vhd:508..528: error[DT0458]: signal n is not resolved and has 5 sources: port o of instance ok_expr, port o of instance ok_signal, port o of instance ok_inertial, port o of instance ok_out and 1 more (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:644..645: note: a source
-- CHECK-NEXT: t.vhd:781..782: note: a source
-- CHECK-NEXT: t.vhd:867..868: note: a source
-- CHECK-NEXT: t.vhd:944..945: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 4);
  port (
    d : in bit_vector(w - 1 downto 0) := "0000";
    o : out natural range 0 to 3 := w - 1);
end entity;
architecture a of leaf is
begin
end architecture;
entity wide is
  port (
    v : in bit_vector := "0";
    o : out natural range 0 to 3 := 5);
end entity;
architecture a of wide is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s3 : bit_vector(2 downto 0);
  signal s4 : bit_vector(3 downto 0);
  signal n : natural range 0 to 3;
  signal n7 : natural range 0 to 7;
begin
  ok_expr : entity work.leaf generic map (3) port map (d => "101", o => n);
  ok_open : entity work.leaf port map (d => open, o => open);
  ok_signal : entity work.leaf generic map (3) port map (d => s3, o => n);
  ok_inertial : entity work.leaf generic map (3) port map (d => inertial s3, o => n);
  ok_out : entity work.leaf generic map (5) port map (d => "10101", o => n);
  ok_idiom : entity work.wide port map (v => s4, o => n7);
  ok_out_open : entity work.wide port map (v => s4, o => open);
  bad_open : entity work.leaf generic map (3) port map (d => open, o => n);
end architecture;
