-- Plays the operation list to the LCD: set up RS and data, pulse E, then
-- wait the execution time of the operation.
library ieee;
use ieee.std_logic_1164.all;
use work.lcd_pkg.all;

entity lcd_ctrl is
  generic (
    CLK_PERIOD : time     := 10 ns;
    T_SETUP    : time     := 60 ns;
    T_PULSE    : time     := 250 ns;
    T_POWER    : time     := 15 us;
    T_SHORT    : time     := 1 us;
    T_LONG     : time     := 4 us;
    LINE1      : string   := "downto";
    LINE2      : string   := "vhdl-2008");
  port (
    clk, rst : in  std_ulogic;
    lcd_rs   : out std_ulogic;
    lcd_e    : out std_ulogic;
    lcd_data : out byte_t;
    clears   : out natural;
    done     : out std_ulogic);
end entity lcd_ctrl;

architecture rtl of lcd_ctrl is
  constant OPS : op_list_t := program(LINE1, LINE2);

  function cycles (t : time) return positive is
  begin
    return (t + CLK_PERIOD - 1 fs) / CLK_PERIOD;
  end function cycles;

  type state_t is (powering, setup, pulse, hold, finished);

  signal state   : state_t := powering;
  signal index   : natural range 0 to OPS'length := 0;
  signal counter : natural := 0;
  signal cleared : natural := 0;
begin
  run : process (clk) is
    variable op          : op_t;
    variable wait_cycles : natural;
    variable kind        : instr_t;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state   <= powering;
        index   <= 0;
        counter <= cycles(T_POWER);
        cleared <= 0;
      elsif counter > 0 then
        counter <= counter - 1;
      else
        op := OPS(index) when index < OPS'length else OPS(OPS'high);
        case state is
          when powering =>
            state   <= setup;
            counter <= cycles(T_SETUP);
          when setup =>
            state   <= pulse;
            counter <= cycles(T_PULSE);
          when pulse =>
            kind := classify(op.data) when op.rs = '0' else i_invalid;
            -- Clear and home take the long execution time whatever the list says.
            with kind select wait_cycles :=
              cycles(T_LONG)  when i_clear | i_home,
              cycles(T_SHORT) when others;
            -- The list may ask for more: the first function set after power-up
            -- also needs the long time.
            if op.delay = d_long or op.delay = d_power then
              wait_cycles := cycles(T_LONG);
            end if;
            if kind = i_clear then
              cleared <= cleared + 1;
            end if;
            state   <= hold;
            counter <= wait_cycles;
          when hold =>
            if index = OPS'length - 1 then
              state <= finished;
            else
              index   <= index + 1;
              state   <= setup;
              counter <= cycles(T_SETUP);
            end if;
          when finished =>
            null;
        end case;
      end if;
    end if;
  end process run;

  drive : process (all) is
    variable op : op_t;
  begin
    op := OPS(index);
    lcd_e <= '1' when state = pulse else '0';
    with state select lcd_rs <=
      op.rs when setup | pulse | hold,
      '0'   when others;
    with state select lcd_data <=
      op.data         when setup | pulse | hold,
      (others => '0') when others;
    done <= '1' when state = finished else '0';
  end process drive;

  clears <= cleared;
end architecture rtl;
