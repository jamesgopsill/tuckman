#[derive(Debug, Clone)]
pub struct TuckmanQuestionnaire {
    // Note. ignore zeroth index and match to question number.
    arr: [u8; 33],
}

impl Default for TuckmanQuestionnaire {
    fn default() -> Self {
        Self { arr: [1u8; 33] }
    }
}

impl TuckmanQuestionnaire {
    pub fn question(key: usize) -> Option<&'static str> {
        match key {
            1 => Some(
                "We try to have set procedures to ensure that things are orderly and run smoothly",
            ),
            2 => Some(
                "We are quick to get on with the task in hand and do not spend too much time on the planning stage",
            ),
            3 => Some(
                "Team feels that we’re all in it together and shares responsibility for the team’s success or failure",
            ),
            4 => Some(
                "We have thorough procedures for agreeing objectives and planning the way we will perform tasks",
            ),
            5 => Some("Team members are afraid or don’t like to ask others for help"),
            6 => Some(
                "We take our teams goals and objectives literally and assume a shared understanding",
            ),
            7 => Some("The team leader tries to keep order and contributes to the task in hand"),
            8 => Some(
                "We do not have fixed procedures, we make them up as the task or project progresses",
            ),
            9 => Some(
                "We generate lots of ideas, but end up not using many because we fail to listen to them, or reject them without fully understanding them",
            ),
            10 => Some(
                "Team members do not fully trust the other members and closely monitor others who are working on a specific task",
            ),
            11 => Some(
                "The team leader ensures that we follow the procedures, do not argue, do not interrupt and keep to the point",
            ),
            12 => Some("We enjoy working together; we have a full and productive time"),
            13 => Some("We have accepted each other as members of the team"),
            14 => Some("The team leader is democratic and collaborative"),
            15 => Some(
                "We are constantly trying to define the goal and what tasks need to be accomplished",
            ),
            16 => Some(
                "Many of the team members have their own ideas about the process and personal agendas are rampant",
            ),
            17 => Some("We fully accept each other’s strengths and weaknesses"),
            18 => Some("We assign specific roles to team members when we are all together"),
            19 => Some("We try to achieve harmony by avoiding conflict"),
            20 => Some(
                "The things we are doing are very different from what we imagined and seem quite difficult to accomplish",
            ),
            21 => Some(
                "There are many abstract discussions of the concepts and issues and some members are impatient with these discussions",
            ),
            22 => Some("We are able to work through group problems"),
            23 => Some("We argue a lot, even if we agree on the real issues"),
            24 => Some(
                "The team is often tempted to go above the original scope of the project or objective",
            ),
            25 => Some("We express criticism of others’ constructed play"),
            26 => Some("There is a close attachment to the team"),
            27 => Some(
                "It feels that we are all working hard, yet little is being accomplished towards our objective",
            ),
            28 => Some("The goals we have established seem unrealistic now"),
            29 => Some(
                "Although we are not fully sure of our goals and issues we are excited and proud to be on the team",
            ),
            30 => Some("We often share personal problems with each other"),
            31 => Some("There is a lot of resisting the tasks in hand"),
            32 => Some("We get a lot of work done"),
            _ => None,
        }
    }

    pub fn set_value(&mut self, qus: usize, val: u8) {
        if qus > 0 && qus < 33 && val > 0 && val < 6 {
            self.arr[qus] = val;
        }
    }

    pub fn get_value(&self, qus: usize) -> Option<u8> {
        if qus > 0 && qus < 33 {
            Some(self.arr[qus])
        } else {
            None
        }
    }

    pub fn forming_score(&self) -> u8 {
        let mut score = 0;
        let indices = [1, 5, 10, 15, 18, 21, 27, 29];
        for i in indices {
            score += self.arr[i];
        }
        score
    }

    pub fn storming_score(&self) -> u8 {
        let mut score = 0;
        let indices = [2, 7, 9, 16, 20, 23, 28, 31];
        for i in indices {
            score += self.arr[i];
        }
        score
    }

    pub fn norming_score(&self) -> u8 {
        let mut score = 0;
        let indices = [4, 6, 11, 13, 19, 24, 25, 30];
        for i in indices {
            score += self.arr[i];
        }
        score
    }

    pub fn performing_score(&self) -> u8 {
        let mut score = 0;
        let indices = [3, 8, 12, 14, 17, 22, 26, 32];
        for i in indices {
            score += self.arr[i];
        }
        score
    }
}
