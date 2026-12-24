pub struct CommandBuffer {
    buffer: &'static mut [u32],
    put_offset: usize,
    get_offset: usize,
}

impl CommandBuffer {
    /// Creates a new `CommandBuffer` with the given buffer.
    pub fn new(buffer: &'static mut [u32]) -> Self {
        CommandBuffer {
            buffer,
            put_offset: 0,
            get_offset: 0,
        }
    }

    /// Returns the current put offset.
    pub fn put_offset(&self) -> usize {
        self.put_offset
    }

    /// Returns the current get offset.
    pub fn get_offset(&self) -> usize {
        self.get_offset
    }

    /// Returns the total size of the buffer.
    pub fn size(&self) -> usize {
        self.buffer.len()
    }

    /// Returns the number of available entries in the buffer.
    pub fn available_entries(&self) -> usize {
        (self.put_offset - self.get_offset + self.buffer.len()) % self.buffer.len()
    }

    /// Advances the put offset by the given count.
    pub fn advance_put(&mut self, count: usize) {
        self.put_offset = (self.put_offset + count) % self.buffer.len();
    }

    /// Writes a command to the buffer at the current put offset.
    pub fn write_command(&mut self, command: u32) -> Result<(), &'static str> {
        if self.available_entries() == 0 {
            return Err("Buffer is full");
        }
        self.buffer[self.put_offset] = command;
        self.advance_put(1);
        Ok(())
    }

    /// Reads a command from the buffer at the current get offset.
    pub fn read_command(&mut self) -> Result<u32, &'static str> {
        if self.available_entries() == self.size() {
            return Err("Buffer is empty");
        }
        let command = self.buffer[self.get_offset];
        self.advance_get(1);
        Ok(command)
    }

    /// Advances the get offset by the given count.
    pub fn advance_get(&mut self, count: usize) {
        self.get_offset = (self.get_offset + count) % self.buffer.len();
    }
}
