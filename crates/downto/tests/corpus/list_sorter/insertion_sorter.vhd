-- A systolic insertion sorter. Each cycle it either inserts one entry into
-- its ascending, stable register list or pops the smallest entry.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.sorter_pkg.all;

entity insertion_sorter is
  generic (
    CELLS    : positive := 8;
    KEY_BITS : positive := 10;
    ID_BITS  : positive := 6
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    push      : in  std_ulogic;
    push_key  : in  unsigned(KEY_BITS - 1 downto 0);
    push_id   : in  unsigned(ID_BITS - 1 downto 0);
    pop       : in  std_ulogic;
    out_valid : out std_ulogic;
    out_key   : out unsigned(KEY_BITS - 1 downto 0);
    out_id    : out unsigned(ID_BITS - 1 downto 0);
    count     : out natural range 0 to CELLS;
    full      : out std_ulogic
  );
end entity insertion_sorter;

architecture rtl of insertion_sorter is
  subtype cell_t is entry_t(key(KEY_BITS - 1 downto 0), id(ID_BITS - 1 downto 0));
  subtype cell_array is entry_array(0 to CELLS - 1)(key(KEY_BITS - 1 downto 0),
                                                    id(ID_BITS - 1 downto 0));

  constant EMPTY : cell_t := empty_entry(KEY_BITS, ID_BITS);

  signal cells_q : cell_array := (others => EMPTY);
  signal used    : natural range 0 to CELLS := 0;
begin
  out_valid <= cells_q(0).valid;
  out_key   <= cells_q(0).key;
  out_id    <= cells_q(0).id;
  count     <= used;
  full      <= cells_q(CELLS - 1).valid;

  update : process (clk) is
    variable incoming : cell_t;
    variable before   : boolean_vector(0 to CELLS - 1);
  begin
    if rising_edge(clk) then
      if rst = '1' then
        cells_q <= (others => EMPTY);
        used    <= 0;
      elsif push = '1' and cells_q(CELLS - 1).valid = '0' then
        incoming := (valid => '1', key => push_key, id => push_id);
        for i in 0 to CELLS - 1 loop
          before(i) := goes_before(push_key, cells_q(i));
        end loop;
        for i in 0 to CELLS - 1 loop
          if not before(i) then
            null;  -- The held entry stays.
          elsif i = 0 then
            cells_q(i) <= incoming;
          elsif before(i - 1) then
            cells_q(i) <= cells_q(i - 1);  -- Shifted up by the insertion.
          else
            cells_q(i) <= incoming;
          end if;
        end loop;
        used <= used + 1;
      elsif pop = '1' and cells_q(0).valid = '1' then
        cells_q <= cells_q(1 to CELLS - 1) & EMPTY;
        used    <= used - 1;
      end if;
    end if;
  end process update;
end architecture rtl;
