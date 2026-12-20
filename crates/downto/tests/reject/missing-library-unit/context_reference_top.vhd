context work.board_ctx;

entity seven_seg is
  port (
    clk   : in  std_ulogic;
    value : in  unsigned(3 downto 0);
    segs  : out std_ulogic_vector(6 downto 0)
  );
end entity seven_seg;

architecture rtl of seven_seg is
  type glyph_table is array (0 to 15) of std_ulogic_vector(6 downto 0);
  constant GLYPHS : glyph_table := (
    "0111111", "0000110", "1011011", "1001111", "1100110", "1101101", "1111101", "0000111",
    "1111111", "1101111", "1110111", "1111100", "0111001", "1011110", "1111001", "1110001"
  );
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      segs <= GLYPHS(to_integer(value));
    end if;
  end process;
end architecture rtl;
