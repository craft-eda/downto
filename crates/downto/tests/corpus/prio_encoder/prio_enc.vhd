library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.prio_pkg.all;

-- Lowest-index-first priority encoder.
entity prio_enc is
  generic (WIDTH : positive := 13);
  port (
    req   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    valid : out std_ulogic;
    index : out unsigned(index_width(WIDTH) - 1 downto 0);
    grant : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity prio_enc;

architecture tree of prio_enc is
  constant LEVELS : natural := clog2(WIDTH);
  constant LEAVES : positive := 2 ** LEVELS;
  subtype index_t is unsigned(index'range);

  type valid_grid is array (0 to LEVELS, 0 to LEAVES - 1) of std_ulogic;
  type index_grid is array (0 to LEVELS, 0 to LEAVES - 1) of index_t;

  signal v   : valid_grid;
  signal idx : index_grid;
begin
  leaf_gen : for i in 0 to LEAVES - 1 generate
    used : if i < WIDTH generate
      v(0, i) <= req(i);
    else padding : generate
      v(0, i) <= '0';
    end generate used;
    idx(0, i) <= to_unsigned(i, index_t'length);
  end generate leaf_gen;

  level_gen : for l in 0 to LEVELS - 1 generate
    nodes : for k in 0 to LEAVES / 2 ** (l + 1) - 1 generate
      v(l + 1, k)   <= v(l, 2 * k) or v(l, 2 * k + 1);
      idx(l + 1, k) <= idx(l, 2 * k) when ?? v(l, 2 * k) else idx(l, 2 * k + 1);
    end generate nodes;
  end generate level_gen;

  valid <= v(LEVELS, 0);
  index <= idx(LEVELS, 0);
  grant <= isolate_lowest(req);
end architecture tree;

architecture flat of prio_enc is
begin
  scan : process (all) is
  begin
    index <= (others => '0');
    search : for i in req'reverse_range loop
      if req(i) then
        index <= to_unsigned(i, index'length);
        exit search;
      end if;
    end loop search;
  end process scan;

  valid <= or req;
  grant <= isolate_lowest(req);
end architecture flat;

configuration prio_enc_flat of prio_enc is
  for flat
  end for;
end configuration prio_enc_flat;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

-- Four-input leaf written with matching case choices.
entity prio4 is
  port (
    req   : in  std_ulogic_vector(3 downto 0);
    valid : out std_ulogic;
    index : out unsigned(1 downto 0)
  );
end entity prio4;

architecture matching of prio4 is
begin
  valid <= req ?/= "0000";

  decode : process (req) is
  begin
    case? req is
      when "---1" => index <= "00";
      when "--10" => index <= "01";
      when "-100" => index <= "10";
      when "1000" => index <= "11";
      when others => index <= "--";
    end case?;
  end process decode;
end architecture matching;
