-- Multiplies a 4x4 tile by a selected matrix, filters each row with its
-- lane configuration and packs the result into a framed record.
library ieee;
use ieee.std_logic_1164.all;
use work.agg_types_pkg.all;

entity tile_engine is
  generic (
    MATRIX_SEL : natural          := 2;
    LANES      : lane_cfg_array_t := DEFAULT_LANES);
  port (
    clk         : in  std_ulogic;
    start       : in  std_ulogic;
    tile_in     : in  tile_t;
    frame_index : in  natural range 0 to 255;
    frame       : out frame_t;
    valid       : out std_ulogic);
end entity tile_engine;

architecture rtl of tile_engine is
  -- Lane configurations renumbered from zero.
  constant CFG : lane_cfg_array_t(0 to 3) := LANES;
begin
  assert LANES'length = 4 report "tile_engine needs four lanes" severity failure;

  compute : process (clk) is
    variable product : tile_t;
    variable rows    : tile_t;
    variable f       : frame_t;
  begin
    if rising_edge(clk) then
      valid <= '0';
      if start = '1' then
        product := multiply(MATRICES(MATRIX_SEL), tile_in);
        for r in rows'range loop
          rows(r) := apply_lane(CFG(r), product(r));
        end loop;
        f := EMPTY_FRAME;
        f.header := header_for(frame_index, MATRIX_SEL);
        for r in tile_t'range loop
          for c in vector4_t'range loop
            f.payload(4 * r + c) := to_byte(rows(r)(c));
          end loop;
        end loop;
        f.check := checksum(f.header & f.payload);
        frame   <= f;
        valid   <= '1';
      end if;
    end if;
  end process compute;
end architecture rtl;
