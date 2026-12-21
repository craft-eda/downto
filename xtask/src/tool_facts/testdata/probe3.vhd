package p5_pkg is
  type mode_t is (plain, \Ext\, \ext\, \q"x\, \a\\b\);
  type temp is range -100 to 100 units
    kel;
    dkel = 10 kel;
  end units;
  subtype small is integer range -20 to 20;
end package;

use work.p5_pkg.all;
entity \Leaf\ is
  generic (S : string := "x"; N : integer := 1; T : time := 1 ns; C : character := 'a';
           M : mode_t := plain; K : small := 0; P : temp := 0 kel; Z : integer := 0);
  port (\D\ : in bit);
end entity;
architecture \Arch\ of \Leaf\ is
  signal \Sig\ : bit_vector(2 downto 0);
  signal \sig\ : bit_vector(3 downto 0);
  signal sig : bit_vector(4 downto 0);
  signal \a"b\ : bit_vector(5 downto 0);
  signal \a\\b\ : bit_vector(6 downto 0);
  signal \x-y(1)\ : bit_vector(1 downto 0);
begin
end architecture;

use work.p5_pkg.all;
entity top5 is end entity;
architecture rtl of top5 is
  signal x : bit;
begin
  u1 : entity work.\Leaf\ generic map (S => "a"" b", N => 3, T => -2 ns, C => '"', M => \Ext\, K => -4, P => -3 kel, Z => 9) port map (\D\ => x);
  u2 : entity work.\Leaf\ generic map (S => "a"",b", N => 4, C => '\', M => \ext\, Z => 8) port map (\D\ => x);
  u3 : entity work.\Leaf\ generic map (S => "", N => 5, M => \q"x\, Z => 7) port map (\D\ => x);
  u4 : entity work.\Leaf\ generic map (S => """", N => 6, M => \a\\b\, Z => 6) port map (\D\ => x);
  u5 : entity work.\Leaf\ generic map (S => "a\b", N => 7, Z => 5) port map (\D\ => x);
  u6 : entity work.\Leaf\ generic map (S => "it's(,)", N => 8, Z => 4) port map (\D\ => x);
  u7 : entity work.\Leaf\ generic map (S => "a"") b", N => 9, Z => 3) port map (\D\ => x);
  \g-x(1)\ : entity work.\Leaf\ generic map (N => 10, Z => 2) port map (\D\ => x);
end architecture;
