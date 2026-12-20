-- Port and pipeline-stage records for a multi-ported register file with
-- write-to-read bypass and an operand forwarding unit.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package regfile_pkg is
  subtype word_t is std_ulogic_vector(31 downto 0);
  subtype reg_t is natural range 0 to 31;

  type read_req_t is record
    en   : std_ulogic;
    addr : reg_t;
  end record read_req_t;

  type write_req_t is record
    en   : std_ulogic;
    addr : reg_t;
    data : word_t;
  end record write_req_t;

  -- Result of an in-flight instruction in a later pipeline stage.
  type stage_result_t is record
    valid : boolean;
    ready : boolean;  -- false while a load has not returned its data
    rd    : reg_t;
    data  : word_t;
  end record stage_result_t;

  type read_req_array is array (natural range <>) of read_req_t;
  type write_req_array is array (natural range <>) of write_req_t;
  type word_array is array (natural range <>) of word_t;
  type stage_array is array (natural range <>) of stage_result_t;

  type forward_src_t is (from_regfile, from_stage, stall);

  constant IDLE_READ  : read_req_t  := (en => '0', addr => 0);
  constant IDLE_WRITE : write_req_t := (en => '0', addr => 0, data => (others => '0'));
  constant EMPTY_STAGE : stage_result_t := (valid => false, ready => true, rd => 0,
                                            data => (others => '0'));

  -- The highest-numbered enabled write port targeting addr, or -1.
  function winning_write(w : write_req_array; addr : reg_t) return integer;
end package regfile_pkg;

package body regfile_pkg is
  function winning_write(w : write_req_array; addr : reg_t) return integer is
  begin
    for i in w'reverse_range loop
      if w(i).en = '1' and w(i).addr = addr then
        return i;
      end if;
    end loop;
    return -1;
  end function winning_write;
end package body regfile_pkg;
