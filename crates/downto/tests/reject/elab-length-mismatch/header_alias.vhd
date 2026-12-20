library ieee;
use ieee.std_logic_1164.all;

entity frame_split is
  generic (
    FRAME : positive := 64;
    HDR   : positive := 8
  );
  port (
    frame_in : in  std_ulogic_vector(FRAME - 1 downto 0);
    kind     : out std_ulogic_vector(3 downto 0);
    length   : out std_ulogic_vector(HDR - 5 downto 0);
    payload  : out std_ulogic_vector(FRAME - HDR - 1 downto 0)
  );
end entity frame_split;

architecture rtl of frame_split is
  alias header : std_ulogic_vector(HDR - 1 downto 0) is frame_in(FRAME - 1 downto FRAME - 16);
  alias body_bits : std_ulogic_vector(FRAME - HDR - 1 downto 0) is frame_in(FRAME - HDR - 1 downto 0);
begin
  kind    <= header(HDR - 1 downto HDR - 4);
  length  <= header(HDR - 5 downto 0);
  payload <= body_bits;

  check : process (frame_in) is
  begin
    assert header /= (header'range => '1')
      report "idle pattern in header" severity note;
  end process check;
end architecture rtl;
