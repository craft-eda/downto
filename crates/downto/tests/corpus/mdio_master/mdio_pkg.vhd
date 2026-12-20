-- Clause 22 management frames: field layout of the 64-bit frame and the
-- register numbers of a generic PHY.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package mdio_pkg is
  subtype phy_addr_t is natural range 0 to 31;
  subtype reg_addr_t is natural range 0 to 31;
  subtype reg_data_t is std_ulogic_vector(15 downto 0);
  subtype bit_index_t is unsigned(5 downto 0);

  -- Preamble (0-31), start and opcode, PHY and register address (32-45),
  -- turnaround (46-47), data (48-63).
  type region_t is (PREAMBLE, HEADER, TURNAROUND, DATA, NOWHERE);

  constant OP_WRITE : std_ulogic_vector(1 downto 0) := "01";
  constant OP_READ  : std_ulogic_vector(1 downto 0) := "10";

  constant REG_CONTROL : reg_addr_t := 0;
  constant REG_STATUS  : reg_addr_t := 1;
  constant REG_ID1     : reg_addr_t := 2;
  constant REG_ID2     : reg_addr_t := 3;
  constant CONTROL_RESET : natural := 15;
  constant STATUS_LINK   : natural := 2;

  type request_t is record
    write : boolean;
    phy   : phy_addr_t;
    reg   : reg_addr_t;
    data  : reg_data_t;
  end record request_t;

  procedure classify(signal index : in bit_index_t; signal region : out region_t);
  function header_bits(req : request_t) return std_ulogic_vector;
end package mdio_pkg;

package body mdio_pkg is
  procedure classify(signal index : in bit_index_t; signal region : out region_t) is
  begin
    with std_ulogic_vector(index) select? region <=
      PREAMBLE   when "0-----",
      HEADER     when "100---" | "1010--" | "10110-",
      TURNAROUND when "10111-",
      DATA       when "11----",
      NOWHERE    when others;
  end procedure classify;

  -- Start, opcode, PHY address and register address: frame bits 32 to 45.
  function header_bits(req : request_t) return std_ulogic_vector is
    variable op : std_ulogic_vector(1 downto 0);
  begin
    op := OP_WRITE when req.write else OP_READ;
    return "01" & op & std_ulogic_vector(to_unsigned(req.phy, 5))
           & std_ulogic_vector(to_unsigned(req.reg, 5));
  end function header_bits;
end package body mdio_pkg;
