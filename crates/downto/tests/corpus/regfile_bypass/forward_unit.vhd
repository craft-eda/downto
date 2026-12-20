-- Operand forwarding: the youngest in-flight stage that writes the source
-- register supplies the operand; if that stage has no data yet the
-- pipeline must stall.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library core_lib;
use core_lib.regfile_pkg.all;

entity forward_unit is
  generic (
    DEPTH : positive := 3
  );
  port (
    src      : in  reg_t;
    rf_value : in  word_t;
    -- index 0 is the youngest stage
    stages   : in  stage_array(0 to DEPTH - 1);
    operand  : out word_t;
    source   : out forward_src_t;
    distance : out natural
  );
end entity forward_unit;

architecture rtl of forward_unit is
begin
  select_operand : process (all) is
  begin
    operand  <= rf_value;
    source   <= from_regfile;
    distance <= DEPTH;
    if src /= 0 then
      youngest_first : for s in stages'range loop
        next youngest_first when not stages(s).valid or stages(s).rd /= src;
        distance <= s;
        if stages(s).ready then
          operand <= stages(s).data;
          source  <= from_stage;
        else
          operand <= (others => '-');
          source  <= stall;
        end if;
        exit youngest_first;
      end loop youngest_first;
    end if;
  end process select_operand;
end architecture rtl;
