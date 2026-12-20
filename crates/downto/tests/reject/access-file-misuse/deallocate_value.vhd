entity packet_pool is
end entity packet_pool;

architecture sim of packet_pool is
  type byte_array is array (natural range <>) of natural range 0 to 255;
  type packet_ptr is access byte_array;
begin
  churn : process is
    variable buf     : packet_ptr;
    variable buf_len : natural;
    variable sum     : natural := 0;
  begin
    for size in 4 to 8 loop
      buf := new byte_array(0 to size - 1);
      for i in buf'range loop
        buf(i) := size;
      end loop;
      buf_len := buf'length;
      for i in buf'range loop
        sum := sum + buf(i);
      end loop;
      deallocate(buf_len);
    end loop;
    report "checksum " & integer'image(sum);
    wait;
  end process churn;
end architecture sim;
