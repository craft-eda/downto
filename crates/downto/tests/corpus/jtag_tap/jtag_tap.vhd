-- Test access port with IDCODE, BYPASS, SAMPLE and a user data register
-- that captures a status word and updates a control word.
library ieee;
use ieee.std_logic_1164.all;
library jtag_lib;
use jtag_lib.jtag_pkg.all;

entity jtag_tap is
  generic (
    IDCODE     : std_ulogic_vector(31 downto 0) := x"1BAD_C0DF";
    USER_WIDTH : positive := 16
  );
  port (
    tck     : in  std_ulogic;
    tms     : in  std_ulogic;
    tdi     : in  std_ulogic;
    trst_n  : in  std_ulogic;
    tdo     : out std_logic;
    pins    : in  std_ulogic_vector(7 downto 0);
    status  : in  std_ulogic_vector(USER_WIDTH - 1 downto 0);
    control : out std_ulogic_vector(USER_WIDTH - 1 downto 0);
    state   : out tap_state_t
  );
end entity jtag_tap;

architecture rtl of jtag_tap is
  signal current     : tap_state_t := TEST_LOGIC_RESET;
  signal ir_shift    : instruction_t := (others => '0');
  signal instruction : instruction_t := I_IDCODE;
  signal id_reg      : std_ulogic_vector(31 downto 0) := (others => '0');
  signal bypass_reg  : std_ulogic := '0';
  signal user_reg    : std_ulogic_vector(USER_WIDTH - 1 downto 0) := (others => '0');
  signal sample_reg  : std_ulogic_vector(7 downto 0) := (others => '0');
  signal control_reg : std_ulogic_vector(USER_WIDTH - 1 downto 0) := (others => '0');
  signal dr_out      : std_ulogic;
begin
  assert IDCODE(0) = '1' report "IDCODE must end in 1" severity failure;

  state   <= current;
  control <= control_reg;

  -- Serial output of the selected data register.
  with instruction select dr_out <=
    id_reg(0)     when I_IDCODE,
    user_reg(0)   when I_USER,
    sample_reg(0) when I_SAMPLE,
    bypass_reg    when others;

  controller : process (tck, trst_n) is
  begin
    if trst_n = '0' then
      current <= TEST_LOGIC_RESET;
    elsif rising_edge(tck) then
      current <= next_state(current, tms);
    end if;
  end process controller;

  registers : process (tck, trst_n) is
  begin
    if trst_n = '0' then
      instruction <= I_IDCODE;
      control_reg <= (others => '0');
    elsif rising_edge(tck) then
      case current is
        when TEST_LOGIC_RESET =>
          instruction <= I_IDCODE;
        when CAPTURE_IR =>
          ir_shift <= IR_CAPTURE;
        when SHIFT_IR =>
          ir_shift <= tdi & ir_shift(IR_WIDTH - 1 downto 1);
        when UPDATE_IR =>
          instruction <= ir_shift;
        when CAPTURE_DR =>
          case instruction is
            when I_IDCODE => id_reg     <= IDCODE;
            when I_USER   => user_reg   <= status;
            when I_SAMPLE => sample_reg <= pins;
            when others   => bypass_reg <= '0';
          end case;
        when SHIFT_DR =>
          case instruction is
            when I_IDCODE => id_reg     <= tdi & id_reg(31 downto 1);
            when I_USER   => user_reg   <= tdi & user_reg(USER_WIDTH - 1 downto 1);
            when I_SAMPLE => sample_reg <= tdi & sample_reg(7 downto 1);
            when others   => bypass_reg <= tdi;
          end case;
        when UPDATE_DR =>
          if instruction = I_USER then
            control_reg <= user_reg;
          end if;
        when others =>
          null;
      end case;
    end if;
  end process registers;

  -- TDO changes on the falling edge and floats outside the shift states.
  output : process (tck, trst_n) is
  begin
    if trst_n = '0' then
      tdo <= 'Z';
    elsif falling_edge(tck) then
      case current is
        when SHIFT_IR => tdo <= ir_shift(0);
        when SHIFT_DR => tdo <= dr_out;
        when others   => tdo <= 'Z';
      end case;
    end if;
  end process output;
end architecture rtl;
