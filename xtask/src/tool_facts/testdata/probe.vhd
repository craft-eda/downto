package probe_pkg is
  type pair is record
    a : integer;
    b : bit;
  end record;
  type outer is record
    p : pair;
    c : bit;
  end record;
  type pair_array is array (natural range <>) of pair;
end package;

use work.probe_pkg.all;
entity leaf is
  generic (R : real := 0.0; R2 : real := 0.1234567; R3 : real := 1.0e10;
           T : time := 5 ns; S : string := "xy"; N : integer := 1);
  port (d : in bit_vector(3 downto 0));
end entity;
architecture a of leaf is
  signal str : string(1 to 3);
  signal rts : string(3 downto 1);
  signal sc : integer range 0 to 9;
  signal pa : pair_array(0 to 1);
  signal o : outer;
begin
end architecture;

entity probe_top is end entity;
use work.probe_pkg.all;
architecture rtl of probe_top is
  component missing_c is port (x : in bit); end component;
  signal v : bit_vector(3 downto 0);
  signal x : bit;
begin
  de : entity work.leaf generic map (R => 1.5, T => 2 us) port map (d => v);
  df : entity work.leaf port map (d => v);
  um : missing_c port map (x => x);
  cg : case 1 generate
    when c_one: 1 => signal s_one : bit; begin end c_one;
    when others =>
  end generate;
  blk : block
    generic (BG : integer := 3);
    generic map (BG => 4);
    port (bp : in bit);
    port map (bp => x);
  begin
  end block;
end architecture;
