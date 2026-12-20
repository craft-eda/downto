-- Reorder buffer: hands out tags in order, accepts responses for any
-- outstanding tag in any order, and retires them strictly in issue order.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library rob_lib;
use rob_lib.rob_pkg.all;

entity reorder_buf is
  generic (
    TAG_BITS : positive := 3;
    WIDTH    : positive := 32
  );
  port (
    clk         : in  std_ulogic;
    rst         : in  std_ulogic;
    -- Allocation of a tag for a new request.
    alloc_req   : in  std_ulogic;
    alloc_grant : out std_ulogic;
    alloc_tag   : out unsigned(TAG_BITS - 1 downto 0);
    -- Out-of-order completions.
    rsp_valid   : in  std_ulogic;
    rsp_tag     : in  unsigned(TAG_BITS - 1 downto 0);
    rsp_data    : in  std_ulogic_vector(WIDTH - 1 downto 0);
    -- In-order retirement.
    ret_valid   : out std_ulogic;
    ret_ready   : in  std_ulogic;
    ret_tag     : out unsigned(TAG_BITS - 1 downto 0);
    ret_data    : out std_ulogic_vector(WIDTH - 1 downto 0);
    -- Number of slots in use.
    occupancy   : out natural range 0 to 2 ** TAG_BITS
  );
end entity reorder_buf;

architecture rtl of reorder_buf is
  constant SLOTS : positive := 2 ** TAG_BITS;

  type data_array is array (0 to SLOTS - 1) of std_ulogic_vector(WIDTH - 1 downto 0);

  signal states : slot_state_vector(0 to SLOTS - 1) := (others => FREE);
  signal data   : data_array;
  signal head   : unsigned(TAG_BITS - 1 downto 0) := (others => '0');
  signal tail   : unsigned(TAG_BITS - 1 downto 0) := (others => '0');
  signal used   : natural range 0 to SLOTS := 0;

  signal grant, retire : boolean;
begin
  grant  <= alloc_req = '1' and used < SLOTS;
  retire <= states(to_integer(head)) = DONE and ret_ready = '1';

  alloc_grant <= '1' when grant else '0';
  alloc_tag   <= tail;
  ret_valid   <= '1' when states(to_integer(head)) = DONE else '0';
  ret_tag     <= head;
  ret_data    <= data(to_integer(head));
  occupancy   <= used;

  slot_regs : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        states <= (others => FREE);
        head   <= (others => '0');
        tail   <= (others => '0');
        used   <= 0;
      else
        if grant then
          states(to_integer(tail)) <= WAITING;
          tail <= tail + 1;
        end if;
        if rsp_valid = '1' then
          assert states(to_integer(rsp_tag)) = WAITING
            report "reorder_buf: response for tag " & integer'image(to_integer(rsp_tag))
              & " in state " & slot_state_t'image(states(to_integer(rsp_tag)))
            severity failure;
          states(to_integer(rsp_tag)) <= DONE;
          data(to_integer(rsp_tag))   <= rsp_data;
        end if;
        if retire then
          states(to_integer(head)) <= FREE;
          head <= head + 1;
        end if;
        -- A slot granted and a slot retired in the same cycle cancel out.
        if grant and not retire then
          used <= used + 1;
        elsif retire and not grant then
          used <= used - 1;
        end if;
      end if;
    end if;
  end process slot_regs;

  consistency : process (clk) is
  begin
    if falling_edge(clk) and rst = '0' then
      assert count_state(states, FREE) = SLOTS - used
        report "reorder_buf: slot map " & state_image(states) & " disagrees with count "
          & integer'image(used)
        severity failure;
    end if;
  end process consistency;
end architecture rtl;
