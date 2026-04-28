/**
 * 协同光标覆盖层
 *
 * <p>显示其他用户的编辑位置和光标。</p>
 */
export function CursorOverlay({ users }: { users: Array<{ id: string; name: string; color: string }> }) {
  return (
    <div className="cursor-overlay">
      {users.map(user => (
        <div
          key={user.id}
          className="cursor-overlay__cursor"
          style={{ '--cursor-color': user.color } as React.CSSProperties}
        >
          <div className="cursor-overlay__arrow" />
          <span className="cursor-overlay__label">{user.name}</span>
        </div>
      ))}
      <style jsx>{`
        .cursor-overlay {
          position: absolute;
          top: 0;
          left: 0;
          right: 0;
          bottom: 0;
          pointer-events: none;
          z-index: 100;
        }
        .cursor-overlay__cursor {
          position: absolute;
          --cursor-color: #0070f3;
        }
        .cursor-overlay__arrow {
          width: 0;
          height: 0;
          border-left: 8px solid transparent;
          border-right: 8px solid transparent;
          border-bottom: 12px solid var(--cursor-color);
        }
        .cursor-overlay__label {
          position: absolute;
          top: 12px;
          left: -8px;
          padding: 2px 6px;
          background: var(--cursor-color);
          color: white;
          font-size: 10px;
          border-radius: 3px;
          white-space: nowrap;
        }
      `}</style>
    </div>
  );
}
