-- Quotation marks that NVC 1.23.1 prints undoubled, so that a default hides
-- a generic and a map item reads as two: nvc --std=2008 -a quotes.vhd -e t,
-- then nvc --std=2008 --dump --elab t gives quotes.nvc-dump.txt; with
-- -e --cover=statement --jit t -r and --cover-export --format=xml, the
-- coverage database gives quotes.nvc-cover.xml.
entity leaf is
  generic (A : string := "x""; constant Z : in STRING := ""z"; B : string := "b");
end entity;
architecture a of leaf is begin end architecture;
entity leaf3 is
  generic (A : string; N : integer; B : string := "b");
end entity;
architecture a of leaf3 is begin end architecture;
entity t is end entity;
architecture a of t is
begin
  u1 : entity work.leaf generic map ("p"", ""q", "r");
  u2 : entity work.leaf3 generic map ("p", 1, "q");
  u3 : entity work.leaf3 generic map ("p"", 1, ""q", 2, "r");
  u4 : entity work.leaf3 generic map ("p"", 1, ""q", 2);
end architecture;
