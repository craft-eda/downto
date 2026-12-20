-- Behavioural PHY management interface: 32 registers with a self-clearing
-- reset bit, read-only status and identifier registers, and answers only to
-- its own address.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.mdio_pkg.all;

entity mdio_phy_model is
  generic (
    PHY_ADDR : phy_addr_t;
    PHY_ID   : std_ulogic_vector(31 downto 0);
    LINK_UP  : boolean := true
  );
  port (
    mdc    : in    std_ulogic;
    mdio   : inout std_logic := 'Z';
    frames : out   natural := 0
  );
end entity mdio_phy_model;

architecture behavioural of mdio_phy_model is
  type regs_t is array (reg_addr_t) of reg_data_t;

  function defaults return regs_t is
    variable regs : regs_t := (others => x"0000");
  begin
    regs(REG_CONTROL) := x"1140";
    regs(REG_STATUS)  := x"7849";
    regs(REG_STATUS)(STATUS_LINK) := '1' when LINK_UP else '0';
    regs(REG_ID1)     := PHY_ID(31 downto 16);
    regs(REG_ID2)     := PHY_ID(15 downto 0);
    return regs;
  end function defaults;

  function writable(reg : reg_addr_t) return boolean is
  begin
    return reg /= REG_STATUS and reg /= REG_ID1 and reg /= REG_ID2;
  end function writable;
begin
  responder : process (mdc) is
    type state_t is (HUNT, HEADER, TURN, READ_OUT, WRITE_IN, SKIP);
    variable state    : state_t := HUNT;
    variable regs     : regs_t := defaults;
    variable ones     : natural := 0;
    variable shreg    : std_ulogic_vector(15 downto 0);
    variable count    : natural := 0;
    variable reg      : reg_addr_t := 0;
    variable is_read  : boolean;
    variable b        : std_ulogic;
    variable n_frames : natural := 0;
  begin
    if rising_edge(mdc) then
      b := to_x01(mdio);
      case state is
        when HUNT =>
          if b = '1' then
            ones := ones + 1;
          elsif ones >= 32 then
            state := HEADER;
            shreg := (0 => b, others => '0');
            count := 1;
          else
            ones := 0;
          end if;

        when HEADER =>
          shreg := shreg(14 downto 0) & b;
          count := count + 1;
          if count = 14 then
            -- shreg(13 downto 0): start, opcode, PHY address, register.
            reg     := to_integer(unsigned(shreg(4 downto 0)));
            is_read := shreg(11 downto 10) = OP_READ;
            n_frames := n_frames + 1;
            frames  <= n_frames;
            if shreg(13 downto 12) /= "01" or to_integer(unsigned(shreg(9 downto 5))) /= PHY_ADDR then
              state := SKIP;
              count := 0;
            else
              state := TURN;
            end if;
          end if;

        when TURN =>
          -- First turnaround bit: drive the second one low when reading.
          if is_read then
            mdio  <= '0';
            shreg := regs(reg);
            state := READ_OUT;
          else
            state := WRITE_IN;
            count := 0;
          end if;
          count := 0;

        when READ_OUT =>
          if count = 16 then
            mdio  <= 'Z';
            state := HUNT;
            ones  := 0;
          else
            mdio  <= shreg(15);
            shreg := shreg(14 downto 0) & '0';
            count := count + 1;
          end if;

        when WRITE_IN =>
          count := count + 1;
          if count > 1 then  -- the second turnaround bit carries no data
            shreg := shreg(14 downto 0) & b;
          end if;
          if count = 17 then
            if not writable(reg) then
              null;
            elsif reg = REG_CONTROL and shreg(CONTROL_RESET) = '1' then
              regs := defaults;
            else
              regs(reg) := shreg;
            end if;
            state := HUNT;
            ones  := 0;
          end if;

        when SKIP =>
          count := count + 1;
          if count = 18 then
            state := HUNT;
            ones  := 0;
          end if;
      end case;
    end if;
  end process responder;
end architecture behavioural;
