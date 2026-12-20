entity frame_buffer is
  generic (ROWS : positive := 4; COLS : positive := 8);
  port (
    clk   : in  bit;
    row   : in  natural range 0 to ROWS - 1;
    col   : in  natural range 0 to COLS - 1;
    pixel : in  bit;
    we    : in  bit;
    line  : out bit_vector(COLS - 1 downto 0)
  );
end entity frame_buffer;

architecture rtl of frame_buffer is
  type pixels_t is array (0 to ROWS - 1, 0 to COLS - 1) of bit;
  signal pixels : pixels_t := (others => (others => '0'));
begin
  write : process (clk) is
  begin
    if clk'event and clk = '1' and we = '1' then
      pixels(row, col) <= pixel;
    end if;
  end process write;

  read : process (pixels, row) is
  begin
    line <= pixels(row);
  end process read;
end architecture rtl;
