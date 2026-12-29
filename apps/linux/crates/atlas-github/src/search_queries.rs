#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchKind {
    Mine,
    Review,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchJob {
    pub kind: SearchKind,
    pub query: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchScope {
    pub repos: Vec<String>,
    pub orgs: Vec<String>,
}

pub const REPOS_PER_QUERY: usize = 5;

pub const SEARCH_DOCUMENT: &str = r#"
query ($q: String!, $after: String) {
  search(type: ISSUE, query: $q, first: 100, after: $after) {
    pageInfo { hasNextPage endCursor }
    nodes {
      __typename
      ... on PullRequest {
        number title url isDraft createdAt updatedAt reviewDecision headRefName mergeable isCrossRepository
        author { __typename login avatarUrl(size: 48) }
        labels(first: 5) { nodes { name } }
        repository { nameWithOwner }
        reviewRequests(first: 1) { totalCount }
        commits(last: 1) {
          nodes {
            commit {
              statusCheckRollup {
                state
                contexts(first: 1) {
                  checkRunCountsByState { state count }
                  statusContextCountsByState { state count }
                }
              }
            }
          }
        }
      }
    }
  }
}
"#;

/// Several `repo:` qualifiers are OR-ed by GitHub, so each chunk covers up to [`REPOS_PER_QUERY`] repos. Organisations get one query
/// each, because mixing `repo:` and `org:` qualifiers would AND them. Without a scope the search is not narrowed (one empty qualifier).
pub fn build_scope_qualifiers(scope: &SearchScope) -> Vec<String> {
    let repos = scope
        .repos
        .chunks(REPOS_PER_QUERY)
        .map(|chunk| chunk.iter().map(|repo| format!("repo:{repo}")).collect::<Vec<_>>().join(" "));
    let orgs = scope.orgs.iter().map(|org| format!("org:{org} archived:false"));
    let all: Vec<String> = repos.chain(orgs).collect();
    if all.is_empty() { vec![String::new()] } else { all }
}

pub fn build_search_jobs(scope: &SearchScope) -> Vec<SearchJob> {
    build_scope_qualifiers(scope)
        .into_iter()
        .flat_map(|qualifiers| {
            [
                SearchJob {
                    kind: SearchKind::Mine,
                    query: format!("is:pr is:open sort:updated-desc author:@me {qualifiers}").trim().to_string(),
                },
                SearchJob {
                    kind: SearchKind::Review,
                    query: format!("is:pr is:open -is:draft sort:updated-desc review-requested:@me {qualifiers}")
                        .trim()
                        .to_string(),
                },
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(repos: &[&str], orgs: &[&str]) -> SearchScope {
        SearchScope {
            repos: repos.iter().map(|s| s.to_string()).collect(),
            orgs: orgs.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn without_a_scope_the_search_is_not_narrowed() {
        let jobs = build_search_jobs(&SearchScope::default());
        let queries: Vec<&str> = jobs.iter().map(|job| job.query.as_str()).collect();
        assert_eq!(
            queries,
            [
                "is:pr is:open sort:updated-desc author:@me",
                "is:pr is:open -is:draft sort:updated-desc review-requested:@me"
            ]
        );
        assert_eq!((jobs[0].kind, jobs[1].kind), (SearchKind::Mine, SearchKind::Review));
    }

    #[test]
    fn repositories_go_five_to_a_query_and_each_organisation_gets_its_own() {
        let many = scope(&["a/1", "a/2", "a/3", "a/4", "a/5", "a/6"], &["acme", "beta"]);
        assert_eq!(
            build_scope_qualifiers(&many),
            [
                "repo:a/1 repo:a/2 repo:a/3 repo:a/4 repo:a/5",
                "repo:a/6",
                "org:acme archived:false",
                "org:beta archived:false"
            ]
        );
        assert_eq!(build_search_jobs(&many).len(), 8);
    }
}
