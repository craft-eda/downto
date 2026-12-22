-- A port of mode in has no source, so its driving value is its default
-- (LRM 6.5.2, 14.7.3.2 e) unless 14.3.5 sets it from an expression actual,
-- and that value must belong to the port's subtype at initialisation
-- (14.7.3.4, 14.7.5.2 c): DT0401 or DT0400 at the default, for a port that
-- is open or associated with a signal, also through inertial. A
-- port of another mode in a design entity without statements has no
-- source either, so its default is checked the same way (bad_out). With
-- statements, its sources decide its driving value, and later_out is not
-- checked in this slice.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s3 : bit_vector(2 downto 0)
-- CHECK-NEXT:   signal n : integer range 0 to 3
-- CHECK-NEXT:   ok_expr: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   ok_open: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   bad_open: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   bad_signal: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   bad_inertial: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   bad_out: work.leaf(a)
-- CHECK-NEXT:     generic w : positive = 5
-- CHECK-NEXT:     port d : in bit_vector(4 downto 0)
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:   later_out: work.driven(a)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     port o : out integer range 0 to 3
-- CHECK-NEXT:     processes: 1 pending
-- CHECK-NEXT: t.vhd:96..102: error[DT0401]: value of length 4 does not match the length 3 of bit_vector (in instance :top:bad_inertial)
-- CHECK-NEXT: t.vhd:96..102: error[DT0401]: value of length 4 does not match the length 3 of bit_vector (in instance :top:bad_open)
-- CHECK-NEXT: t.vhd:96..102: error[DT0401]: value of length 4 does not match the length 3 of bit_vector (in instance :top:bad_signal)
-- CHECK-NEXT: t.vhd:140..145: error[DT0400]: value 4 is outside the range 0 to 3 of integer (in instance :top:bad_out)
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
entity driven is
  generic (w : positive := 4);
  port (o : out natural range 0 to 3 := w);
end entity;
architecture a of driven is
begin
  o <= 0;
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s3 : bit_vector(2 downto 0);
  signal n : natural range 0 to 3;
begin
  ok_expr : entity work.leaf generic map (3) port map (d => "101", o => n);
  ok_open : entity work.leaf port map (d => open, o => open);
  bad_open : entity work.leaf generic map (3) port map (d => open, o => n);
  bad_signal : entity work.leaf generic map (3) port map (d => s3, o => n);
  bad_inertial : entity work.leaf generic map (3) port map (d => inertial s3, o => n);
  bad_out : entity work.leaf generic map (5) port map (d => "10101", o => n);
  later_out : entity work.driven port map (o => n);
end architecture;
