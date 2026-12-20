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
    payload  : out std_ulogic_vector(FRAME - HDR - 1 downto 0);
    idle     : out std_ulogic
  );
end entity frame_split;

architecture rtl of frame_split is
  constant IDLE_HDR : std_ulogic_vector(HDR - 1 downto 0) := x"ffff";
  alias header : std_ulogic_vector(HDR - 1 downto 0) is frame_in(FRAME - 1 downto FRAME - HDR);
  alias body_bits : std_ulogic_vector(FRAME - HDR - 1 downto 0) is frame_in(FRAME - HDR - 1 downto 0);
begin
  kind    <= header(HDR - 1 downto HDR - 4);
  length  <= header(HDR - 5 downto 0);
  payload <= body_bits;
  idle    <= '1' when header = IDLE_HDR else '0';
end architecture rtl;
