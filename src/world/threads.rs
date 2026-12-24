use std::{
    collections::VecDeque,
    sync::{Arc, Condvar, Mutex, mpsc},
    thread,
};

use crate::world::chunks::chunk_tasks::{ChunkTask, ChunkTaskRes};

pub struct ThreadPool {
    queue: Arc<Mutex<VecDeque<ChunkTask>>>,
    condvar: Arc<Condvar>,
    threads: Vec<thread::JoinHandle<()>>,
    pub results: mpsc::Receiver<ChunkTaskRes>,
}

impl ThreadPool {
    pub fn new() -> Self {
        let count = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let condvar = Arc::new(Condvar::new());

        let (tx, rx) = mpsc::channel();

        let mut threads = Vec::new();

        for _ in 0..count {
            let queue = Arc::clone(&queue);
            let condvar = Arc::clone(&condvar);
            let tx = tx.clone();

            let handle = thread::spawn(move || {
                loop {
                    let task = {
                        let mut tasks = queue.lock().unwrap();

                        loop {
                            if let Some(task) = tasks.pop_front() {
                                break task;
                            }

                            tasks = condvar.wait(tasks).unwrap();
                        }
                    };

                    if matches!(task, ChunkTask::Stop) {
                        break;
                    }
                    let result = task.execute();
                    if tx.send(result).is_err() {
                        break;
                    }
                }
            });

            threads.push(handle);
        }
        Self {
            queue,
            condvar,
            threads,
            results: rx,
        }
    }
    pub fn push(&self, task: ChunkTask) {
        let mut tasks = self.queue.lock().unwrap();
        tasks.push_front(task);
        self.condvar.notify_one();
    }

    pub fn pop(&self) -> ChunkTask {
        let mut tasks = self.queue.lock().unwrap();

        loop {
            if let Some(task) = tasks.pop_front() {
                return task;
            }

            tasks = self.condvar.wait(tasks).unwrap();
        }
    }

    pub fn shutdown(self) {
        let mut tasks = self.queue.lock().unwrap();
        for _ in 0..self.threads.len() {
            tasks.push_back(ChunkTask::Stop);
        }

        for worker in self.threads {
            let _ = worker.join();
        }
    }
}
