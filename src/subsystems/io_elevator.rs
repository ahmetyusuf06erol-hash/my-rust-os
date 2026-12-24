use core::cmp::Ordering;

const MAX_REQUESTS: usize = 16;

#[derive(Debug, Clone, Copy)]
struct SectorRequest {
    lba: u64,
    // Add other fields as needed
}

impl SectorRequest {
    fn new(lba: u64) -> Self {
        SectorRequest { lba }
    }
}

struct SectorRequestQueue {
    requests: [Option<SectorRequest>; MAX_REQUESTS],
    head: usize,
    tail: usize,
}

impl SectorRequestQueue {
    fn new() -> Self {
        SectorRequestQueue {
            requests: [None; MAX_REQUESTS],
            head: 0,
            tail: 0,
        }
    }

    fn is_full(&self) -> bool {
        (self.tail + 1) % MAX_REQUESTS == self.head
    }

    fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    fn insert(&mut self, request: SectorRequest) {
        if self.is_full() {
            panic!("Queue is full");
        }
        self.requests[self.tail] = Some(request);
        self.tail = (self.tail + 1) % MAX_REQUESTS;
    }

    fn pop_nearest_lba(&mut self, current_lba: u64) -> Option<SectorRequest> {
        if self.is_empty() {
            return None;
        }

        let mut nearest_index = self.head;
        let mut nearest_distance = u64::MAX;

        for i in 0..MAX_REQUESTS {
            let index = (self.head + i) % MAX_REQUESTS;
            if let Some(request) = self.requests[index] {
                let distance = match request.lba.cmp(&current_lba) {
                    Ordering::Less => current_lba - request.lba,
                    Ordering::Greater => request.lba - current_lba,
                    Ordering::Equal => 0,
                };
                if distance < nearest_distance {
                    nearest_distance = distance;
                    nearest_index = index;
                }
            }
        }

        let request = self.requests[nearest_index].take();
        if nearest_index == self.head {
            self.head = (self.head + 1) % MAX_REQUESTS;
        } else {
            for i in 0..(nearest_index - self.head) {
                self.requests[(self.head + i) % MAX_REQUESTS] = self.requests[(self.head + i + 1) % MAX_REQUESTS];
            }
            self.head = (self.head + 1) % MAX_REQUESTS;
        }

        request
    }
}
