package pixel_fmt is
  function bits_per_pixel(format : string) return positive;
end package pixel_fmt;

package body pixel_fmt is
  function bits_per_pixel(format : string) return positive is
  begin
    if format = "RGB565" then
      return 16;
    elsif format = "RGB888" then
      return 24;
    elsif format = "MONO8" then
      return 8;
    end if;
    assert false report "unknown pixel format " & format severity failure;
    return 1;
  end function;
end package body pixel_fmt;

library ieee;
use ieee.std_logic_1164.all;
use work.pixel_fmt.all;

entity pixel_port is
  generic (FORMAT : string := "RGB556");
  port (
    clk   : in  std_ulogic;
    pixel : in  std_ulogic_vector(bits_per_pixel(FORMAT) - 1 downto 0);
    luma  : out std_ulogic_vector(7 downto 0)
  );
end entity pixel_port;

architecture rtl of pixel_port is
begin
  luma <= pixel(pixel'high downto pixel'high - 7) when rising_edge(clk);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity video_top is
end entity video_top;

architecture sim of video_top is
  signal clk  : std_ulogic := '0';
  signal pix  : std_ulogic_vector(15 downto 0) := (others => '0');
  signal luma : std_ulogic_vector(7 downto 0);
begin
  u : entity work.pixel_port port map (clk => clk, pixel => pix, luma => luma);
end architecture sim;
