-- Sequential radix-4 Booth multiplier: one recoded digit per clock, so an
-- N-bit product takes ceil(N / 2) accumulate cycles.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library arith_lib;
use arith_lib.booth_pkg.all;

entity booth_seq is
  generic (WIDTH : positive := 16);
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    start   : in  std_ulogic;
    a       : in  signed(WIDTH - 1 downto 0);
    b       : in  signed(WIDTH - 1 downto 0);
    busy    : out std_ulogic;
    done    : out std_ulogic;
    product : out signed(2 * WIDTH - 1 downto 0)
  );
end entity booth_seq;

architecture fsm of booth_seq is
  constant DIGS : positive := (WIDTH + 1) / 2;
  type state_t is (idle, accumulate, finish);
  signal state  : state_t := idle;
  signal digits : digit_array(0 to DIGS - 1);
  signal mcand  : signed(WIDTH - 1 downto 0);
  signal acc    : signed(2 * WIDTH - 1 downto 0);
  signal index  : natural range 0 to DIGS - 1;

  attribute algorithm of fsm : architecture is "radix-4 booth, one digit per cycle";
begin
  busy <= '0' when state = idle else '1';

  step : process (clk) is
    variable pp : signed(2 * WIDTH - 1 downto 0);
  begin
    if rising_edge(clk) then
      done <= '0';
      if rst = '1' then
        state <= idle;
      else
        case state is
          when idle =>
            if start = '1' then
              digits <= recode(b);
              mcand  <= a;
              acc    <= (others => '0');
              index  <= 0;
              state  <= state_t'succ(state);
            end if;
          when accumulate =>
            pp  := shift_left(partial(mcand, digits(index), 2 * WIDTH), 2 * index);
            acc <= acc + pp;
            if index = DIGS - 1 then
              state <= state_t'succ(state);
            else
              index <= index + 1;
            end if;
          when finish =>
            product <= acc;
            done    <= '1';
            state   <= state_t'low;
        end case;
      end if;
    end if;
  end process step;
end architecture fsm;
