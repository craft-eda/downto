-- Strings in generic and port clauses and generic maps, as NVC 1.23.1 prints
-- them: nvc --std=2008 -a strings.vhd -e t, then nvc --std=2008 --dump --elab t
-- gives strings.nvc-dump.txt.
entity leaf is
  generic (S : string := "q; constant Z : in INTEGER := 7"; N : integer := 3; T : string := "x""y"; U : string := "u");
  port (p : in string := "a; signal b : in bit"; q : in bit := '0');
end entity;
architecture a of leaf is begin end architecture;
entity t is end entity;
architecture a of t is
  signal s3 : string(1 to 20);
begin
  u1 : entity work.leaf generic map ("ab", 5) port map (p => s3);
  u2 : entity work.leaf generic map ("a"", ""b", 5) port map (p => s3);
  u3 : entity work.leaf generic map ("a", 5, "c", "d") port map (p => s3);
  u4 : entity work.leaf generic map (U => "w", N => 4) port map (p => s3);
end architecture;
